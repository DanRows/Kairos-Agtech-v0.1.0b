use actix_web::{web, HttpResponse};
use serde::Deserialize;
use once_cell::sync::Lazy;
use std::sync::Mutex;
use std::collections::VecDeque;

use crate::errors::AppError;
use crate::config::AppConfig;
use crate::metrics;

// Ring buffer de errores en memoria (máx 256)
static ERROR_RING: Lazy<Mutex<VecDeque<serde_json::Value>>> = Lazy::new(|| Mutex::new(VecDeque::with_capacity(256)));

pub fn push_error_line(line: serde_json::Value) {
    let mut guard = ERROR_RING.lock().unwrap();
    if guard.len() >= 256 { guard.pop_front(); }
    guard.push_back(line);
}

#[derive(Deserialize)]
pub struct DebugLimit { pub limit: Option<usize> }

pub async fn debug_config(config: web::Data<AppConfig>) -> Result<HttpResponse, AppError> {
    let c = config.get_ref();
    let sanitized = serde_json::json!({
        "jwt_issuer": c.jwt_issuer,
        "jwt_audience": c.jwt_audience,
        "enable_refresh_cookie": c.enable_refresh_cookie,
        "refresh_ttl_days": c.refresh_ttl_days,
        "web_base_url": c.web_base_url,
        "debug_enabled": c.debug_enabled,
        "debug_routing": c.debug_routing,
        "trace_auth": c.trace_auth,
        "trace_sql": c.trace_sql,
        "log_format": c.log_format,
        // Valores de runtime útiles
        "env": {
            "RUST_LOG": std::env::var("RUST_LOG").ok(),
            "ALLOW_REFRESH_BODY": std::env::var("ALLOW_REFRESH_BODY").ok(),
        }
    });
    Ok(HttpResponse::Ok().json(sanitized))
}

pub async fn debug_last_errors(query: web::Query<DebugLimit>) -> Result<HttpResponse, AppError> {
    let limit = query.limit.unwrap_or(100);
    let guard = ERROR_RING.lock().unwrap();
    let items: Vec<_> = guard.iter().rev().take(limit).cloned().collect();
    Ok(HttpResponse::Ok().json(serde_json::json!({"items": items})))
}

pub async fn debug_echo(body: String, req: actix_web::HttpRequest) -> Result<HttpResponse, AppError> {
    let mut headers = serde_json::Map::new();
    for (k, v) in req.headers().iter() {
        if let Ok(val) = v.to_str() { headers.insert(k.to_string(), serde_json::Value::String(val.to_string())); }
    }
    // No loggear cuerpo en servidor para evitar secretos
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "headers": headers,
        "body_len": body.len(),
        "body": if body.len() <= 2048 { serde_json::Value::String(body) } else { serde_json::Value::String("<truncated>".to_string()) },
    })))
}

#[derive(Deserialize)]
pub struct FlowRequest {
    pub email: String,
    pub password: String,
}

// Orquesta login -> me -> refresh -> logout, devolviendo request_ids y status
pub async fn debug_flow(
    payload: web::Json<FlowRequest>,
    config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // No dependemos de gloo_net en el servidor; usamos reqwest con runtime actual
    let base = format!("http://127.0.0.1:{}", config.server_port);
    let mut steps = Vec::new();

    // 1) login (automatic role detection)
    let login_path = "/auth/login";
    let login_body = serde_json::json!({"email": payload.email, "password": payload.password});
    let login_url = format!("{}{}", base, login_path);
    let login_resp = reqwest::Client::new()
        .post(&login_url)
        .header("Content-Type", "application/json")
        .json(&login_body)
        .send()
        .await
        .map_err(|e| AppError::InternalServerError(format!("login request failed: {}", e)))?;
    let login_status = login_resp.status().as_u16();
    let login_req_id = login_resp.headers().get("x-request-id").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    let login_json: serde_json::Value = login_resp.json().await.unwrap_or(serde_json::json!({}));
    let access = login_json.get("access_token").and_then(|v| v.as_str()).unwrap_or("").to_string();
    steps.push(serde_json::json!({"step":"login","status":login_status,"request_id":login_req_id}));

    // 2) me
    let me_url = format!("{}/auth/me", base);
    let me_resp = reqwest::Client::new()
        .get(&me_url)
        .bearer_auth(&access)
        .send()
        .await
        .map_err(|e| AppError::InternalServerError(format!("me request failed: {}", e)))?;
    let me_status = me_resp.status().as_u16();
    let me_req_id = me_resp.headers().get("x-request-id").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    steps.push(serde_json::json!({"step":"me","status":me_status,"request_id":me_req_id}));

    // 3) refresh
    let refresh_url = format!("{}/auth/refresh", base);
    let refresh_resp = reqwest::Client::new()
        .post(&refresh_url)
        .header("Content-Type", "application/json")
        .json(&serde_json::json!({"refresh_token":""}))
        .send()
        .await
        .map_err(|e| AppError::InternalServerError(format!("refresh request failed: {}", e)))?;
    let refresh_status = refresh_resp.status().as_u16();
    let refresh_req_id = refresh_resp.headers().get("x-request-id").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    steps.push(serde_json::json!({"step":"refresh","status":refresh_status,"request_id":refresh_req_id}));

    // 4) logout
    let logout_url = format!("{}/auth/logout", base);
    let logout_resp = reqwest::Client::new()
        .post(&logout_url)
        .bearer_auth(&access)
        .send()
        .await
        .map_err(|e| AppError::InternalServerError(format!("logout request failed: {}", e)))?;
    let logout_status = logout_resp.status().as_u16();
    let logout_req_id = logout_resp.headers().get("x-request-id").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    steps.push(serde_json::json!({"step":"logout","status":logout_status,"request_id":logout_req_id}));

    Ok(HttpResponse::Ok().json(serde_json::json!({"steps": steps})))
}

pub async fn debug_routes() -> Result<HttpResponse, AppError> {
    // Registro semi-estático de rutas principales y guardas (actualiza al cambiar `routes.rs`)
    let routes = serde_json::json!([
        {"scope": "/health", "method": "GET", "guards": []},
        {"scope": "/auth/login", "method": "POST", "guards": []},
        {"scope": "/auth/register", "method": "POST", "guards": []},
        {"scope": "/auth/register_as", "method": "POST", "guards": []},
        {"scope": "/auth/refresh", "method": "POST", "guards": []},
        {"scope": "/auth/me", "method": "GET", "guards": ["AuthMiddleware"]},
        {"scope": "/auth/logout", "method": "POST", "guards": ["AuthMiddleware"]},
        {"scope": "/auth/logout_all", "method": "POST", "guards": ["AuthMiddleware"]},
        {"scope": "/public/auth/send_verification", "method": "POST", "guards": []},
        {"scope": "/public/auth/verify", "method": "GET|POST", "guards": []},
        {"scope": "/public/auth/forgot_password", "method": "POST", "guards": []},
        {"scope": "/public/auth/reset_password", "method": "POST", "guards": []},
        {"scope": "/lots/*", "method": "*", "guards": ["ProducerAuthMiddleware","RoleGuard(producer)"]},
        {"scope": "/shipments/*", "method": "*", "guards": ["AuthMiddleware","RoleGuard(transporter)"]},
        {"scope": "/purchases/*", "method": "*", "guards": ["AuthMiddleware","RoleGuard(consumer)"]},
        {"scope": "/configs", "method": "GET", "guards": ["AuthMiddleware","RoleGuard(admin)"]},
        {"scope": "/reports", "method": "GET", "guards": ["AuthMiddleware","RoleGuard(admin)"]},
        {"scope": "/logs", "method": "GET", "guards": ["AuthMiddleware","RoleGuard(admin)"]},
        {"scope": "/logs/auth_events", "method": "GET", "guards": ["AuthMiddleware","RoleGuard(admin)"]},
        {"scope": "/debug/*", "method": "*", "guards": ["AuthMiddleware","RoleGuard(admin)","DEBUG_ENABLED"]}
    ]);
    Ok(HttpResponse::Ok().json(serde_json::json!({"routes": routes})))
}

#[derive(Deserialize)]
pub struct MetricsWindow { pub window_minutes: Option<i64> }

pub async fn debug_metrics(query: web::Query<MetricsWindow>) -> Result<HttpResponse, AppError> {
    let snap = metrics::snapshot(query.window_minutes);
    Ok(HttpResponse::Ok().json(snap))
}


