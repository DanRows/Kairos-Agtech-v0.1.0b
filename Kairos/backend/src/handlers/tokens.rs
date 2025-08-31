use actix_web::{web, HttpResponse, HttpRequest, cookie::Cookie};
use sha2::{Digest, Sha256};
use chrono::Duration;
use crate::{database::DbPool, errors::AppError, models::refresh_token::RefreshToken, auth::jwt::create_token, config::AppConfig};
use tracing::warn;
use serde::Deserialize;
use crate::metrics;
use crate::sql_trace;

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

pub async fn refresh(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    req: HttpRequest,
    body: Option<web::Json<RefreshRequest>>,
) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get()?;
    let allow_body = std::env::var("ALLOW_REFRESH_BODY").unwrap_or_default() == "1";
    let provided = if config.enable_refresh_cookie {
        req.cookie(&config.refresh_cookie_name).map(|c| c.value().to_string())
    } else if allow_body {
        body.map(|b| b.refresh_token.clone())
    } else {
        None
    }.ok_or_else(|| AppError::Unauthorized("Missing refresh token".into()))?;
    let mut hasher = Sha256::new();
    hasher.update(provided.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());

    // Buscar token por hash
    use diesel::prelude::*;
    use crate::schema::refresh_tokens::dsl as rt;

    let token: crate::models::refresh_token::RefreshToken = sql_trace::trace("refresh_token_lookup", || {
        rt::refresh_tokens
            .filter(rt::token_hash.eq(token_hash.as_str()))
            .first(&mut conn)
    }).map_err(|_| AppError::Unauthorized("Invalid refresh token".into()))?;

    if token.revoked_at.is_some() || token.expires_at < chrono::Utc::now() {
        // Reuse detection: si el token ya está revocado, revocar todas las sesiones del usuario
        warn!(user_id = %token.user_id, "refresh_reuse_detected_revoking_all");
        let _ = RefreshToken::revoke_all_for_user(&mut conn, token.user_id, Some("reuse-detected".into()));
        return Err(AppError::Unauthorized("Refresh token expired or revoked".into()));
    }

    // Generar nuevo access token
    let access = create_token(&token.user_id.to_string(), "", &token.role, &config)?;

    // Rotar refresh: crear uno nuevo con parent_jti
    let new_plain = nanoid::nanoid!(64);
    let mut hasher2 = Sha256::new();
    hasher2.update(new_plain.as_bytes());
    let new_hash = format!("{:x}", hasher2.finalize());
    let new_jti = uuid::Uuid::new_v4().to_string();
    let expires_at = chrono::Utc::now() + Duration::days(30);

    // Capturar metadata básica de sesión
    let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());

    sql_trace::trace("refresh_token_create", || RefreshToken::create(
        &mut conn,
        token.user_id,
        new_hash.clone(),
        new_jti.clone(),
        Some(token.jti.clone()),
        expires_at,
        ua.clone(),
        ip.clone(),
        token.role.clone(),
    ))?;

    // Revocar el anterior
    let _ = sql_trace::trace("refresh_token_revoke_old", || RefreshToken::revoke(&mut conn, token.id, Some("rotated".into())));
    log::info!(target: "auth", "refresh_rotated user_id={} role={}", token.user_id, token.role);
    metrics::record("refresh_rotated");
    // Auditoría
    let _ = crate::models::auth_event::AuthEvent::log(
        &mut conn,
        Some(token.user_id),
        "refresh_rotated",
        Some(new_jti.clone()),
        ip.clone(),
        ua.clone(),
        None,
    );

    let mut response = HttpResponse::Ok();
    if config.enable_refresh_cookie {
        let cookie = Cookie::build(config.refresh_cookie_name.clone(), new_plain.clone())
            .http_only(true)
            .same_site(actix_web::cookie::SameSite::Lax)
            .secure(config.cookie_secure)
            .path("/")
            .max_age(actix_web::cookie::time::Duration::days(config.refresh_ttl_days))
            .finish();
        response.cookie(cookie);
    }
    Ok(response.json(serde_json::json!({
        "access_token": access.access_token,
        "accessToken": access.access_token,
        "token_type": access.token_type,
        "expires_in": access.expires_in,
        "refresh_token": if config.enable_refresh_cookie { "" } else { &new_plain },
    })))
}
