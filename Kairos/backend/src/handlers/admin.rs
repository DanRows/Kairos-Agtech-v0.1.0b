use actix_web::{web, HttpResponse};
use crate::{errors::AppError, database::DbPool, config::AppConfig};
use serde::Deserialize;
use chrono::{DateTime, Utc};
use diesel::RunQueryDsl;

// Skeletons mínimos para admin scopes
pub async fn list_reports() -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "reports": [],
        "message": "skeleton list_reports"
    })))
}

pub async fn list_logs() -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "logs": [],
        "message": "skeleton list_logs"
    })))
}

pub async fn list_configs() -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "configs": [],
        "message": "skeleton list_configs"
    })))
}

#[derive(Deserialize)]
pub struct AuthEventQuery {
    pub event_type: Option<String>,
    pub user_id: Option<uuid::Uuid>,
    pub start: Option<DateTime<Utc>>, // ISO8601
    pub end: Option<DateTime<Utc>>,   // ISO8601
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

/// GET /logs/auth_events?event_type=...&user_id=...&start=...&end=...&page=1&per_page=20
pub async fn list_auth_events(
    pool: web::Data<DbPool>,
    q: web::Query<AuthEventQuery>,
) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get()?;
    let page = q.page.unwrap_or(1);
    let per_page = q.per_page.unwrap_or(20);
    let (items, total) = crate::models::auth_event::AuthEvent::list_filtered(
        &mut conn,
        q.event_type.as_deref(),
        q.user_id,
        q.start,
        q.end,
        page,
        per_page,
    )?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "data": items,
        "page": page,
        "per_page": per_page,
        "total": total,
    })))
}

// Health de autenticación: checks básicos de configuración y DB
pub async fn health_auth(pool: web::Data<DbPool>, config: web::Data<AppConfig>) -> Result<HttpResponse, AppError> {
    let mut diagnostics = serde_json::Map::new();
    // JWT
    diagnostics.insert("jwt_secret_len".into(), serde_json::json!(config.jwt_secret.len()));
    diagnostics.insert("jwt_issuer".into(), serde_json::json!(&config.jwt_issuer));
    diagnostics.insert("jwt_audience".into(), serde_json::json!(&config.jwt_audience));
    // DB connectivity mínima: SELECT 1
    let ok_db = pool.get().map(|mut conn| diesel::sql_query("SELECT 1").execute(&mut conn).is_ok()).unwrap_or(false);
    diagnostics.insert("db_check".into(), serde_json::json!(ok_db));
    // Tablas claves
    let mut tables_ok = serde_json::Map::new();
    if let Ok(mut conn) = pool.get() {
        use diesel::prelude::*;
        #[derive(diesel::QueryableByName)]
        struct RegclassRow { #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)] pub to_regclass: Option<String> }
        let rt_ok = diesel::sql_query("SELECT to_regclass('public.refresh_tokens') AS to_regclass")
            .get_result::<RegclassRow>(&mut conn)
            .map(|row| row.to_regclass.is_some())
            .unwrap_or(false);
        let ae_ok = diesel::sql_query("SELECT to_regclass('public.auth_events') AS to_regclass")
            .get_result::<RegclassRow>(&mut conn)
            .map(|row| row.to_regclass.is_some())
            .unwrap_or(false);
        tables_ok.insert("refresh_tokens".into(), serde_json::json!(rt_ok));
        tables_ok.insert("auth_events".into(), serde_json::json!(ae_ok));
    }
    diagnostics.insert("tables".into(), serde_json::Value::Object(tables_ok));
    Ok(HttpResponse::Ok().json(serde_json::Value::Object(diagnostics)))
}



