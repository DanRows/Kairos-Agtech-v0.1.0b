use actix_web::{web, HttpResponse, cookie::{Cookie, SameSite}, HttpMessage};
use crate::{
    config::AppConfig,
    database::DbPool,
    errors::AppError,
    models::producer::Producer,
    auth::jwt::create_token,
};
use kairos_common::{LoginRequest, RegisterProducerRequest};
use std::collections::HashMap;
use crate::models::db_types::ProducerStatus;
use crate::models::{consumer::Consumer, transporter::Transporter};
use crate::models::refresh_token::RefreshToken;
use rand::{distributions::Alphanumeric, Rng};
use sha2::{Digest, Sha256};
use chrono::Duration;
// tracing::info may be enabled later when TRACE_AUTH is used
use serde::Deserialize;
use diesel::prelude::*;
use crate::metrics;
use crate::sql_trace;

// Dev: payload alternativo de registro según especificación
#[derive(Deserialize)]
pub struct SpecRegisterRequest {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub terms_accepted: bool,
    #[allow(dead_code)]
    pub captcha_token: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum AuthRegisterPayload {
    Producer(RegisterProducerRequest),
    Spec(SpecRegisterRequest),
}

#[derive(Deserialize)]
pub struct RegisterAsRequest {
    pub role: String,
    pub full_name: String,
    pub email: String,
    pub password: String,
    pub farm_name: Option<String>,
    pub phone: Option<String>,
    pub language_preference: Option<kairos_common::Language>,
}



pub async fn login(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<LoginRequest>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get().map_err(AppError::from)?;

    // Rate limiting simple en memoria por email (best-effort, no persistente)
    // Nota: Para producción, usar Redis o DB.
    static ATTEMPTS: once_cell::sync::Lazy<std::sync::Mutex<HashMap<String, (u32, i64)>>> = once_cell::sync::Lazy::new(|| std::sync::Mutex::new(HashMap::new()));
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
        let mut map = ATTEMPTS.lock().unwrap();
        let entry = map.entry(request.email.clone()).or_insert((0, now));
        // reset ventana cada 60s
        if now - entry.1 > 60 { *entry = (0, now); }
        if entry.0 >= 10 { return Err(AppError::Unauthorized("Too many login attempts, try later".into())); }
    }

    // Inicio para normalizar timings
    let start_time = std::time::Instant::now();

    // Capturar metadata de request
    let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
    let request_id = req.extensions().get::<String>().cloned();

    // Utilidad para registrar fallo y responder con el shape requerido
    let respond_failed = |conn: &mut diesel::PgConnection, ip: Option<String>, ua: Option<String>, reason: &str, request_id: &Option<String>| -> HttpResponse {
        let _ = crate::models::auth_event::AuthEvent::log(
            conn,
            None,
            "login_failed",
            None,
            ip.clone(),
            ua.clone(),
            Some(serde_json::json!({
                "path": "/auth/login",
                "method": "POST",
                "reason": reason,
                "request_id": request_id
            })),
        );
        if std::env::var("TRACE_AUTH").unwrap_or_default() == "1" {
            log::warn!(target: "auth_trace", "login_failed reason={} ip={:?} ua={:?} request_id={:?}", reason, ip, ua, request_id);
        }
        HttpResponse::Unauthorized().json(serde_json::json!({
            "error": "login_failed",
            "reason": reason,
        }))
    };

    // Intentos en orden: producer -> consumer -> transporter
    // 1) Producer
    if let Ok(producer) = sql_trace::trace("producer_authenticate", || Producer::authenticate(&mut conn, &request.email, &request.password)) {
        // Estado de cuenta
        if !producer.email_verified {
            let resp = respond_failed(&mut conn, ip.clone(), ua.clone(), "not_verified", &request_id);
            // Normalización de timing
            let elapsed = start_time.elapsed();
        if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
            return Ok(resp);
        }
        if !producer.is_active {
            let resp = respond_failed(&mut conn, ip.clone(), ua.clone(), "inactive", &request_id);
            let elapsed = start_time.elapsed();
        if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
            return Ok(resp);
        }
        if producer.status != ProducerStatus::Approved {
            let resp = respond_failed(&mut conn, ip.clone(), ua.clone(), "not_approved", &request_id);
            let elapsed = start_time.elapsed();
        if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
            return Ok(resp);
        }
        // OK -> emitir tokens
        let elapsed = start_time.elapsed();
        if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
        return create_authenticated_response(
            &mut conn,
            &config,
            &req,
            producer.id,
            &producer.email,
            "producer",
            "/auth/login"
        ).await;
    }

    // 2) Consumer
    if let Ok(user) = sql_trace::trace("consumer_authenticate", || Consumer::authenticate(&mut conn, &request.email, &request.password)) {
        if !user.email_verified {
            let resp = respond_failed(&mut conn, ip.clone(), ua.clone(), "not_verified", &request_id);
            let elapsed = start_time.elapsed();
            if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
            return Ok(resp);
        }
        if !user.is_active {
            let resp = respond_failed(&mut conn, ip.clone(), ua.clone(), "inactive", &request_id);
            let elapsed = start_time.elapsed();
            if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
            return Ok(resp);
        }
        let elapsed = start_time.elapsed();
        if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
        return create_authenticated_response(
            &mut conn,
            &config,
            &req,
            user.id,
            &user.email,
            "consumer",
            "/auth/login"
        ).await;
    }

    // 3) Transporter
    if let Ok(user) = sql_trace::trace("transporter_authenticate", || Transporter::authenticate(&mut conn, &request.email, &request.password)) {
        if !user.email_verified {
            let resp = respond_failed(&mut conn, ip.clone(), ua.clone(), "not_verified", &request_id);
            let elapsed = start_time.elapsed();
            if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
            return Ok(resp);
        }
        if !user.is_active {
            let resp = respond_failed(&mut conn, ip.clone(), ua.clone(), "inactive", &request_id);
            let elapsed = start_time.elapsed();
            if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
            return Ok(resp);
        }
        let elapsed = start_time.elapsed();
        if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
        return create_authenticated_response(
            &mut conn,
            &config,
            &req,
            user.id,
            &user.email,
            "transporter",
            "/auth/login"
        ).await;
    }

    // Si ninguno autenticó, invalid_credentials
    let mut map = ATTEMPTS.lock().unwrap();
    if let Some(ent) = map.get_mut(&request.email) { ent.0 += 1; }
    metrics::record("login_failed");
    let resp = respond_failed(&mut conn, ip.clone(), ua.clone(), "invalid_credentials", &request_id);
    let elapsed = start_time.elapsed();
    if elapsed < std::time::Duration::from_millis(120) { tokio::time::sleep(std::time::Duration::from_millis(120) - elapsed).await; }
    Ok(resp)
}



pub async fn register(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    payload: web::Json<AuthRegisterPayload>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get().map_err(AppError::from)?;
    match payload.into_inner() {
        AuthRegisterPayload::Producer(request) => {
            // Flujo existente para compatibilidad con UI (dev)
            log::info!(target: "auth", "register_attempt path=/auth/register email={}", request.email);
            if Producer::find_by_email(&mut conn, &request.email).is_ok() {
                log::warn!(target: "auth", "register_failed reason=email_exists email={}", request.email);
                let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
                let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
                let _ = crate::models::auth_event::AuthEvent::log(
                    &mut conn,
                    None,
                    "register_failed",
                    None,
                    ip,
                    ua,
                    Some(serde_json::json!({"path":"/auth/register","method":"POST","reason":"email_exists"})),
                );
                return Err(AppError::BadRequest("Email already exists".to_string()));
            }
            let mut producer = Producer::create(&mut conn, request)?;
            if config.auto_verify_on_register || config.auto_approve_on_register {
                use crate::schema::producers::dsl as p;
                if config.auto_verify_on_register && !producer.email_verified {
                    diesel::update(p::producers.find(producer.id)).set(p::email_verified.eq(true)).execute(&mut conn)?;
                    producer.email_verified = true;
                }
                if config.auto_approve_on_register && producer.status != crate::models::db_types::ProducerStatus::Approved {
                    diesel::update(p::producers.find(producer.id)).set(p::status.eq(crate::models::db_types::ProducerStatus::Approved)).execute(&mut conn)?;
                    producer.status = crate::models::db_types::ProducerStatus::Approved;
                }
            }
            let token = create_token(&producer.id.to_string(), &producer.email, "producer", &config)?;
            let refresh_plain: String = rand::thread_rng().sample_iter(&Alphanumeric).take(64).map(char::from).collect();
            let mut hasher = Sha256::new();
            hasher.update(refresh_plain.as_bytes());
            let token_hash = format!("{:x}", hasher.finalize());
            let jti = uuid::Uuid::new_v4().to_string();
            let expires_at = chrono::Utc::now() + Duration::days(config.refresh_ttl_days);
            let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
            let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
            RefreshToken::create(
                &mut conn,
                producer.id,
                token_hash,
                jti.clone(),
                None,
                expires_at,
                ua.clone(),
                ip.clone(),
                "producer".to_string(),
            )?;
            let mut response = HttpResponse::Created();
            if config.enable_refresh_cookie {
                let cookie = Cookie::build(config.refresh_cookie_name.clone(), refresh_plain.clone())
                    .http_only(true)
                    .same_site(SameSite::Lax)
                    .secure(config.cookie_secure)
                    .path("/")
                    .max_age(actix_web::cookie::time::Duration::days(config.refresh_ttl_days))
                    .finish();
                response.cookie(cookie);
            }
            let _ = crate::models::auth_event::AuthEvent::log(
                &mut conn,
                Some(producer.id),
                "register_ok",
                None,
                ip.clone(),
                ua.clone(),
                None,
            );
            log::info!(target: "auth", "register_ok user_id={} role=producer", producer.id);
            Ok(response.json(serde_json::json!({
                "access_token": token.access_token,
                "token_type": token.token_type,
                "expires_in": token.expires_in,
                "refresh_token": if config.enable_refresh_cookie { "".to_string() } else { refresh_plain },
                "role": "producer"
            })))
        }
        AuthRegisterPayload::Spec(spec) => {
            // Flujo según especificación (dev): crear usuario y devolver mensaje + user_id
            log::info!(target: "auth", "register_attempt path=/auth/register(spec) email={}", spec.email);
            if !spec.terms_accepted {
                return Err(AppError::BadRequest("Terms must be accepted".into()));
            }
            if Producer::find_by_email(&mut conn, &spec.email).is_ok() {
                log::warn!(target: "auth", "register_failed reason=email_exists email={}", spec.email);
                let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
                let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
                let _ = crate::models::auth_event::AuthEvent::log(
                    &mut conn,
                    None,
                    "register_failed",
                    None,
                    ip,
                    ua,
                    Some(serde_json::json!({"path":"/auth/register","method":"POST","reason":"email_exists"})),
                );
                return Err(AppError::BadRequest("Email already exists".to_string()));
            }
            let register_req = RegisterProducerRequest {
                full_name: format!("{} {}", spec.first_name.trim(), spec.last_name.trim()),
                email: spec.email.clone(),
                password: spec.password.clone(),
                farm_name: None,
                phone: None,
                language_preference: Some(kairos_common::Language::Spanish),
            };
            let mut producer = Producer::create(&mut conn, register_req)?;
            if config.auto_verify_on_register || config.auto_approve_on_register {
                use crate::schema::producers::dsl as p;
                if config.auto_verify_on_register && !producer.email_verified {
                    diesel::update(p::producers.find(producer.id)).set(p::email_verified.eq(true)).execute(&mut conn)?;
                    producer.email_verified = true;
                }
                if config.auto_approve_on_register && producer.status != crate::models::db_types::ProducerStatus::Approved {
                    diesel::update(p::producers.find(producer.id)).set(p::status.eq(crate::models::db_types::ProducerStatus::Approved)).execute(&mut conn)?;
                    producer.status = crate::models::db_types::ProducerStatus::Approved;
                }
            }
            // Auditoría registro
            let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
            let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
            let _ = crate::models::auth_event::AuthEvent::log(
                &mut conn,
                Some(producer.id),
                "register_ok",
                None,
                ip.clone(),
                ua.clone(),
                None,
            );
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "message": "Registration successful. Please check your email to verify your account.",
                "user_id": producer.id
            })))
        }
    }
}

// Registro unificado con rol explícito. Por ahora sólo soporta producer.
pub async fn register_as(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<RegisterAsRequest>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    match request.role.to_ascii_lowercase().as_str() {
        "producer" => {
            let register_req = RegisterProducerRequest {
                full_name: request.full_name.clone(),
                email: request.email.clone(),
                password: request.password.clone(),
                farm_name: request.farm_name.clone(),
                phone: request.phone.clone(),
                language_preference: request.language_preference,
            };
            let mut conn = pool.get().map_err(AppError::from)?;
            log::info!(target: "auth", "register_attempt path=/auth/register_as role=producer email={}", register_req.email);
            if crate::models::producer::Producer::find_by_email(&mut conn, &register_req.email).is_ok() {
                log::warn!(target: "auth", "register_failed reason=email_exists role=producer email={}", register_req.email);
                let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
                let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
                let _ = crate::models::auth_event::AuthEvent::log(
                    &mut conn,
                    None,
                    "register_failed",
                    None,
                    ip,
                    ua,
                    Some(serde_json::json!({"path":"/auth/register_as","method":"POST","reason":"email_exists","role":"producer"})),
                );
                return Err(AppError::BadRequest("Email already exists".to_string()));
            }
            let mut user = crate::models::producer::Producer::create(&mut conn, register_req)?;
            if config.auto_verify_on_register || config.auto_approve_on_register {
                use crate::schema::producers::dsl as p;
                if config.auto_verify_on_register && !user.email_verified {
                    diesel::update(p::producers.find(user.id)).set(p::email_verified.eq(true)).execute(&mut conn)?;
                    user.email_verified = true;
                }
                if config.auto_approve_on_register && user.status != crate::models::db_types::ProducerStatus::Approved {
                    diesel::update(p::producers.find(user.id)).set(p::status.eq(crate::models::db_types::ProducerStatus::Approved)).execute(&mut conn)?;
                    user.status = crate::models::db_types::ProducerStatus::Approved;
                }
            }
            let role_val = "producer".to_string();
            let token = create_token(&user.id.to_string(), &user.email, &role_val, &config)?;
            let refresh_plain: String = rand::thread_rng().sample_iter(&Alphanumeric).take(64).map(char::from).collect();
            let mut hasher = Sha256::new();
            hasher.update(refresh_plain.as_bytes());
            let token_hash = format!("{:x}", hasher.finalize());
            let jti = uuid::Uuid::new_v4().to_string();
            let expires_at = chrono::Utc::now() + Duration::days(config.refresh_ttl_days);
            let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
            let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
            RefreshToken::create(&mut conn, user.id, token_hash, jti.clone(), None, expires_at, ua.clone(), ip.clone(), role_val.clone())?;
            let mut response = HttpResponse::Created();
            if config.enable_refresh_cookie {
                let cookie = Cookie::build(config.refresh_cookie_name.clone(), refresh_plain.clone())
                    .http_only(true)
                    .same_site(SameSite::Lax)
                    .secure(config.cookie_secure)
                    .path("/")
                    .max_age(actix_web::cookie::time::Duration::days(config.refresh_ttl_days))
                    .finish();
                response.cookie(cookie);
            }
            let _ = crate::models::auth_event::AuthEvent::log(&mut conn, Some(user.id), "register_ok", None, ip.clone(), ua.clone(), None);
            log::info!(target: "auth", "register_ok user_id={} role=producer", user.id);
            Ok(response.json(serde_json::json!({
                "access_token": token.access_token,
                "token_type": token.token_type,
                "expires_in": token.expires_in,
                "refresh_token": if config.enable_refresh_cookie { "".to_string() } else { refresh_plain },
                "role": role_val
            })))
        }
        "consumer" => {
            let mut conn = pool.get().map_err(AppError::from)?;
            log::info!(target: "auth", "register_attempt path=/auth/register_as role=consumer email={}", request.email);
            if crate::models::consumer::Consumer::find_by_email(&mut conn, &request.email).is_ok() {
                log::warn!(target: "auth", "register_failed reason=email_exists role=consumer email={}", request.email);
                let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
                let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
                let _ = crate::models::auth_event::AuthEvent::log(
                    &mut conn,
                    None,
                    "register_failed",
                    None,
                    ip,
                    ua,
                    Some(serde_json::json!({"path":"/auth/register_as","method":"POST","reason":"email_exists","role":"consumer"})),
                );
                return Err(AppError::BadRequest("Email already exists".to_string()));
            }
            let mut user = crate::models::consumer::Consumer::create(&mut conn, request.full_name.clone(), request.email.clone(), request.password.clone(), request.phone.clone(), request.language_preference.map(Into::into))?;
            if config.auto_verify_on_register && !user.email_verified {
                use crate::schema::consumers::dsl as c;
                diesel::update(c::consumers.find(user.id)).set(c::email_verified.eq(true)).execute(&mut conn)?;
                user.email_verified = true;
            }
            let role_val = "consumer".to_string();
            let token = create_token(&user.id.to_string(), &user.email, &role_val, &config)?;
            let refresh_plain: String = rand::thread_rng().sample_iter(&Alphanumeric).take(64).map(char::from).collect();
            let mut hasher = Sha256::new();
            hasher.update(refresh_plain.as_bytes());
            let token_hash = format!("{:x}", hasher.finalize());
            let jti = uuid::Uuid::new_v4().to_string();
            let expires_at = chrono::Utc::now() + Duration::days(30);
            let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
            let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
            RefreshToken::create(&mut conn, user.id, token_hash, jti.clone(), None, expires_at, ua.clone(), ip.clone(), role_val.clone())?;
            let mut response = HttpResponse::Created();
            if config.enable_refresh_cookie {
                let cookie = Cookie::build(config.refresh_cookie_name.clone(), refresh_plain.clone())
                    .http_only(true)
                    .same_site(SameSite::Lax)
                    .secure(config.cookie_secure)
                    .path("/")
                    .max_age(actix_web::cookie::time::Duration::days(config.refresh_ttl_days))
                    .finish();
                response.cookie(cookie);
            }
            let _ = crate::models::auth_event::AuthEvent::log(&mut conn, Some(user.id), "register_ok", None, ip.clone(), ua.clone(), None);
            log::info!(target: "auth", "register_ok user_id={} role=consumer", user.id);
            Ok(response.json(serde_json::json!({
                "access_token": token.access_token,
                "token_type": token.token_type,
                "expires_in": token.expires_in,
                "refresh_token": if config.enable_refresh_cookie { "".to_string() } else { refresh_plain },
                "role": role_val
            })))
        }
        "transporter" => {
            let mut conn = pool.get().map_err(AppError::from)?;
            log::info!(target: "auth", "register_attempt path=/auth/register_as role=transporter email={}", request.email);
            if crate::models::transporter::Transporter::find_by_email(&mut conn, &request.email).is_ok() {
                log::warn!(target: "auth", "register_failed reason=email_exists role=transporter email={}", request.email);
                let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
                let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
                let _ = crate::models::auth_event::AuthEvent::log(
                    &mut conn,
                    None,
                    "register_failed",
                    None,
                    ip,
                    ua,
                    Some(serde_json::json!({"path":"/auth/register_as","method":"POST","reason":"email_exists","role":"transporter"})),
                );
                return Err(AppError::BadRequest("Email already exists".to_string()));
            }
            let mut user = crate::models::transporter::Transporter::create(&mut conn, request.full_name.clone(), request.email.clone(), request.password.clone(), request.phone.clone(), request.language_preference.map(Into::into))?;
            if config.auto_verify_on_register && !user.email_verified {
                use crate::schema::transporters::dsl as t;
                diesel::update(t::transporters.find(user.id)).set(t::email_verified.eq(true)).execute(&mut conn)?;
                user.email_verified = true;
            }
            let role_val = "transporter".to_string();
            let token = create_token(&user.id.to_string(), &user.email, &role_val, &config)?;
            let refresh_plain: String = rand::thread_rng().sample_iter(&Alphanumeric).take(64).map(char::from).collect();
            let mut hasher = Sha256::new();
            hasher.update(refresh_plain.as_bytes());
            let token_hash = format!("{:x}", hasher.finalize());
            let jti = uuid::Uuid::new_v4().to_string();
            let expires_at = chrono::Utc::now() + Duration::days(30);
            let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
            let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
            RefreshToken::create(&mut conn, user.id, token_hash, jti.clone(), None, expires_at, ua.clone(), ip.clone(), role_val.clone())?;
            let mut response = HttpResponse::Created();
            if config.enable_refresh_cookie {
                let cookie = Cookie::build(config.refresh_cookie_name.clone(), refresh_plain.clone())
                    .http_only(true)
                    .same_site(SameSite::Lax)
                    .secure(config.cookie_secure)
                    .path("/")
                    .max_age(actix_web::cookie::time::Duration::days(config.refresh_ttl_days))
                    .finish();
                response.cookie(cookie);
            }
            let _ = crate::models::auth_event::AuthEvent::log(&mut conn, Some(user.id), "register_ok", None, ip.clone(), ua.clone(), None);
            log::info!(target: "auth", "register_ok user_id={} role=transporter", user.id);
            Ok(response.json(serde_json::json!({
                "access_token": token.access_token,
                "token_type": token.token_type,
                "expires_in": token.expires_in,
                "refresh_token": if config.enable_refresh_cookie { "".to_string() } else { refresh_plain },
                "role": role_val
            })))
        }
        _ => Err(AppError::BadRequest("Unsupported role for registration".into())),
    }
}
pub async fn logout(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    req: actix_web::HttpRequest,
    body: Option<web::Json<crate::auth::handlers::LogoutRequest>>,
) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get()?;
    let logout_all_requested = body.as_ref().map(|b| b.logout_all_devices).unwrap_or(false);
    if logout_all_requested {
        // Revocar todas las sesiones del usuario autenticado (si hay claims)
        if let Some(claims) = req.extensions().get::<crate::auth::jwt::Claims>() {
            let _ = crate::models::refresh_token::RefreshToken::revoke_all_for_user(&mut conn, claims.sub, Some("logout_all".into()));
            let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
            let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
            let _ = crate::models::auth_event::AuthEvent::log(
                &mut conn,
                Some(claims.sub),
                "logout_all",
                None,
                ip,
                ua,
                Some(serde_json::json!({"path":"/auth/logout","method":"POST","via":"body"})),
            );
        }
        return Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Logged out successfully"})));
    }
    // Si hay cookie, revocar por hash
    if let Some(cookie) = req.cookie(&config.refresh_cookie_name) {
        let plain = cookie.value().to_string();
        let mut hasher = sha2::Sha256::new();
        use sha2::Digest;
        hasher.update(plain.as_bytes());
        let token_hash = format!("{:x}", hasher.finalize());
        use crate::schema::refresh_tokens::dsl as rt;
        use diesel::prelude::*;
        if let Ok(token) = rt::refresh_tokens
            .filter(rt::token_hash.eq(token_hash))
            .first::<crate::models::refresh_token::RefreshToken>(&mut conn) {
            let _ = crate::models::refresh_token::RefreshToken::revoke(&mut conn, token.id, Some("logout".into()));
            // Auditoría logout
            let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
            let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
            let _ = crate::models::auth_event::AuthEvent::log(
                &mut conn,
                Some(token.user_id),
                "logout",
                Some(token.jti.clone()),
                ip,
                ua,
                Some(serde_json::json!({"path":"/auth/logout","method":"POST"})),
            );
        }
    }
    Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Logged out"})))
}

pub async fn logout_all(
    pool: web::Data<DbPool>,
    _config: web::Data<AppConfig>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get()?;
    // Tomar user_id directamente de Claims (independiente del rol)
    if let Some(claims) = req.extensions().get::<crate::auth::jwt::Claims>() {
        let _ = crate::models::refresh_token::RefreshToken::revoke_all_for_user(&mut conn, claims.sub, Some("logout_all".into()));
        // Auditoría logout_all
        let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
        let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
        let _ = crate::models::auth_event::AuthEvent::log(
            &mut conn,
            Some(claims.sub),
            "logout_all",
            None,
            ip,
            ua,
            Some(serde_json::json!({"path":"/auth/logout_all","method":"POST"})),
        );
    }
    Ok(HttpResponse::Ok().json(serde_json::json!({"message": "All sessions revoked"})))
}

pub async fn me(
    pool: web::Data<DbPool>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Extraer claims del middleware genérico o RoleGuard
    let claims = req.extensions().get::<crate::auth::jwt::Claims>().cloned()
        .ok_or_else(|| AppError::Unauthorized("Missing claims".to_string()))?;
    let mut conn = pool.get()?;
    // Resolver perfil mínimo según rol
    let profile = match claims.role.to_ascii_lowercase().as_str() {
        "producer" => {
            let p = crate::models::producer::Producer::find_by_id(&mut conn, claims.sub)?;
            serde_json::json!({"user_id": p.id, "role": "producer", "full_name": p.full_name, "email": p.email})
        }
        "consumer" => {
            let c = crate::models::consumer::Consumer::find_by_id(&mut conn, claims.sub)?;
            serde_json::json!({"user_id": c.id, "role": "consumer", "full_name": c.full_name, "email": c.email})
        }
        "transporter" => {
            let t = crate::models::transporter::Transporter::find_by_id(&mut conn, claims.sub)?;
            serde_json::json!({"user_id": t.id, "role": "transporter", "full_name": t.full_name, "email": t.email})
        }
        "admin" => {
            // En esta fase no hay entidad admin específica; devolver shape mínimo
            serde_json::json!({"user_id": claims.sub, "role": "admin"})
        }
        _ => serde_json::json!({"user_id": claims.sub, "role": claims.role}),
    };
    Ok(HttpResponse::Ok().json(profile))
} 

// =========================================
// Endpoints alias según especificación (dev)
// =========================================

#[derive(Deserialize)]
pub struct VerifyOnlyTokenRequest { pub token: String }

#[derive(Deserialize)]
pub struct ForgotPasswordEmailRequest {
    pub email: String,
    #[allow(dead_code)]
    pub captcha_token: Option<String>,
}

#[derive(Deserialize)]
pub struct ResetPasswordByTokenRequest {
    pub token: String,
    pub new_password: String,
}

#[derive(Deserialize)]
pub struct LogoutRequest { pub logout_all_devices: bool }

// Implementaciones reales debajo usando extractores en firma (separadas para claridad)

pub async fn verify_email_token_only_post(
    pool: web::Data<DbPool>,
    body: web::Json<VerifyOnlyTokenRequest>,
) -> Result<HttpResponse, AppError> {
    use sha2::Digest;
    use crate::schema::email_verification_tokens::dsl as t;
    let mut conn = pool.get()?;
    let mut hasher = Sha256::new();
    hasher.update(body.token.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());
    // Buscar token válido
    let row: crate::models::verification::EmailVerificationToken = t::email_verification_tokens
        .filter(t::token_hash.eq(token_hash))
        .filter(t::used_at.is_null())
        .filter(t::expires_at.gt(chrono::Utc::now()))
        .first(&mut conn)
        .map_err(AppError::from)?;
    // Activar usuario (producer)
    use crate::schema::producers::dsl as p;
    diesel::update(p::producers.find(row.user_id)).set(p::email_verified.eq(true)).execute(&mut conn)?;
    let _ = crate::models::verification::EmailVerificationToken::mark_used(&mut conn, row.id)?;
    let _ = crate::models::auth_event::AuthEvent::log(&mut conn, Some(row.user_id), "verification_applied", None, None, None, None);
    Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Email verified successfully. You can now log in."})))
}

pub async fn forgot_password_by_email(
    pool: web::Data<DbPool>,
    _config: web::Data<AppConfig>,
    body: web::Json<ForgotPasswordEmailRequest>,
) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get()?;
    // Throttling básico por email (dev)
    static RESET_THR: once_cell::sync::Lazy<std::sync::Mutex<HashMap<String, (u32, i64)>>> = once_cell::sync::Lazy::new(|| std::sync::Mutex::new(HashMap::new()));
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
        let mut map = RESET_THR.lock().unwrap();
        let entry = map.entry(body.email.clone()).or_insert((0, now));
        if now - entry.1 > 3600 { *entry = (0, now); }
        if entry.0 >= 3 { return Ok(HttpResponse::Accepted().json(serde_json::json!({"message":"If the email exists, you will receive reset instructions."}))); }
        entry.0 += 1;
    }
    if let Ok(user) = crate::models::producer::Producer::find_by_email(&mut conn, &body.email) {
        let plain: String = rand::thread_rng().sample_iter(&Alphanumeric).take(48).map(char::from).collect();
        let _ = crate::models::verification::PasswordResetToken::create(&mut conn, user.id, &plain);
        let _ = crate::models::auth_event::AuthEvent::log(&mut conn, Some(user.id), "reset_send", None, None, None, None);
        // En dev no enviamos email aquí; el endpoint público ya soporta retorno de token si se usa
    }
    Ok(HttpResponse::Accepted().json(serde_json::json!({
        "message": "If the email exists, you will receive reset instructions."
    })))
}

pub async fn reset_password_by_token(
    pool: web::Data<DbPool>,
    body: web::Json<ResetPasswordByTokenRequest>,
) -> Result<HttpResponse, AppError> {
    use sha2::Digest;
    use crate::schema::password_reset_tokens::dsl as t;
    let mut conn = pool.get()?;
    // Validación mínima de contraseña (dev)
    if body.new_password.len() < 8 { return Err(AppError::BadRequest("Password too short".into())); }
    let mut hasher = Sha256::new();
    hasher.update(body.token.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());
    let row: crate::models::verification::PasswordResetToken = t::password_reset_tokens
        .filter(t::token_hash.eq(token_hash))
        .filter(t::used_at.is_null())
        .filter(t::expires_at.gt(chrono::Utc::now()))
        .first(&mut conn)
        .map_err(AppError::from)?;
    // Actualizar contraseña (producer)
    use argon2::{Argon2, PasswordHasher};
    use argon2::password_hash::{SaltString, rand_core::OsRng};
    use crate::schema::producers::dsl as p;
    let salt = SaltString::generate(&mut OsRng);
    let hashed = Argon2::default().hash_password(body.new_password.as_bytes(), &salt)?.to_string();
    diesel::update(p::producers.find(row.user_id)).set(p::password_hash.eq(hashed)).execute(&mut conn)?;
    let _ = crate::models::verification::PasswordResetToken::mark_used(&mut conn, row.id)?;
    let _ = RefreshToken::revoke_all_for_user(&mut conn, row.user_id, Some("password_reset".into()));
    let _ = crate::models::auth_event::AuthEvent::log(&mut conn, Some(row.user_id), "password_reset", None, None, None, None);
    Ok(HttpResponse::Ok().json(serde_json::json!({"message":"Password reset successfully. Please log in with your new password."})))
}

// Helper para centralizar la lógica de autenticación y generación de tokens
async fn create_authenticated_response(
    conn: &mut diesel::PgConnection,
    config: &AppConfig,
    req: &actix_web::HttpRequest,
    user_id: uuid::Uuid,
    email: &str,
    role: &str,
    path: &str,
) -> Result<HttpResponse, AppError> {
    log::info!(target: "auth", "login_ok user_id={} role={}", user_id, role);
    metrics::record("login_ok");
    
    let token = create_token(&user_id.to_string(), email, role, config)?;
    let refresh_plain: String = rand::thread_rng().sample_iter(&Alphanumeric).take(64).map(char::from).collect();
    let mut hasher = Sha256::new();
    hasher.update(refresh_plain.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());
    let jti = uuid::Uuid::new_v4().to_string();
    let expires_at = chrono::Utc::now() + Duration::days(config.refresh_ttl_days);
    let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
    
    RefreshToken::create(
        conn,
        user_id,
        token_hash,
        jti.clone(),
        None,
        expires_at,
        ua.clone(),
        ip.clone(),
        role.to_string(),
    )?;
    
    let mut response = HttpResponse::Ok();
    if config.enable_refresh_cookie {
        let cookie = Cookie::build(config.refresh_cookie_name.clone(), refresh_plain.clone())
            .http_only(true)
            .same_site(SameSite::Lax)
            .secure(config.cookie_secure)
            .path("/")
            .max_age(actix_web::cookie::time::Duration::days(config.refresh_ttl_days))
            .finish();
        response.cookie(cookie);
    }
    
    // Auditoría login ok
    let request_id = req.extensions().get::<String>().cloned();
    let _ = crate::models::auth_event::AuthEvent::log(
        conn,
        Some(user_id),
        "login_ok",
        Some(jti.clone()),
        ip.clone(),
        ua.clone(),
        Some(serde_json::json!({
            "path": path,
            "method": "POST",
            "role": role,
            "request_id": request_id
        })),
    );
    
    Ok(response.json(serde_json::json!({
        "access_token": token.access_token,
        "token_type": token.token_type,
        "expires_in": token.expires_in,
        "refresh_token": if config.enable_refresh_cookie { "".to_string() } else { refresh_plain },
        "role": role
    })))
}