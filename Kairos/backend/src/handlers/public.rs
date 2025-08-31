use actix_web::{web, HttpResponse};
use crate::{
    config::AppConfig,
    database::DbPool,
    errors::AppError,
    models::{event::Event, lot::Lot},
    schema::lots::dsl as lots_dsl,
};
use diesel::prelude::*;

pub async fn health() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
}

// Endpoints de verificación de email y reset de contraseña (stubs por ahora, listos para integrar mailer)
// use actix_web::HttpRequest;
use crate::models::verification::{EmailVerificationToken, PasswordResetToken};
use rand::{distributions::Alphanumeric, Rng};
use std::collections::HashMap;
use sha2::{Digest, Sha256};
// use chrono::Duration;
use serde::Deserialize;
use tracing::info;

#[derive(Deserialize)]
pub struct VerifySendRequest { pub user_id: uuid::Uuid, pub email: Option<String> }
pub async fn send_email_verification(pool: web::Data<DbPool>, config: web::Data<AppConfig>, body: web::Json<VerifySendRequest>) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get()?;
    log::info!(target: "auth", "verify_send_attempt user_id={}", body.user_id);
    // Throttling básico en memoria por user_id/email
    static VERIF_THROTTLE: once_cell::sync::Lazy<std::sync::Mutex<HashMap<String, (u32, i64)>>> = once_cell::sync::Lazy::new(|| std::sync::Mutex::new(HashMap::new()));
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let key = format!("verif:{}", body.user_id);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
        let mut map = VERIF_THROTTLE.lock().unwrap();
        let entry = map.entry(key).or_insert((0, now));
        if now - entry.1 > 60 { *entry = (0, now); }
        if entry.0 >= 5 { return Err(AppError::Unauthorized("Too many verification requests, try later".into())); }
        entry.0 += 1;
    }
    let plain: String = rand::thread_rng().sample_iter(&Alphanumeric).take(48).map(char::from).collect();
    let _row = EmailVerificationToken::create(&mut conn, body.user_id, &plain)?;
    // Auditoría: solicitud de envío de verificación
    let _ = crate::models::auth_event::AuthEvent::log(
        &mut conn,
        Some(body.user_id),
        "verification_send",
        None,
        None,
        None,
        None,
    );
    info!(user_id = %body.user_id, "verification_token_created");
    // Enviar email si hay configuración SMTP
    if let (Some(host), Some(port), Some(user), Some(pass), Some(from)) = (
        config.smtp_host.clone(),
        config.smtp_port,
        config.smtp_user.clone(),
        config.smtp_pass.clone(),
        config.mail_from.clone(),
    ) {
        let verify_url = format!("{}/verify-email?user_id={}&token={}", config.web_base_url, body.user_id, plain);
        let to = body.email.clone().unwrap_or(from.clone());
        let _ = tokio::spawn(async move {
            use lettre::{Message, SmtpTransport, Transport};
            let email = Message::builder()
                .from(from.parse().unwrap())
                .to(to.parse().unwrap())
                .subject("Kairos - Verificación de Email")
                .body(format!("Haz clic para verificar tu email: {}\nSi no funciona, copia este token: {}", verify_url, plain))
                .unwrap();
            let mailer = SmtpTransport::relay(&host).unwrap().port(port).credentials(lettre::transport::smtp::authentication::Credentials::new(user, pass)).build();
            let _ = mailer.send(&email);
        });
        Ok(HttpResponse::Accepted().json(serde_json::json!({"message": "Verification email sent"})))
    } else {
        // Dev: devolver token en cuerpo
        Ok(HttpResponse::Accepted().json(serde_json::json!({"token": plain})))
    }
}

#[derive(Deserialize)]
pub struct VerifyApplyRequest { pub user_id: uuid::Uuid, pub token: String }
// POST (dev): body JSON con token
pub async fn verify_email_post(pool: web::Data<DbPool>, body: web::Json<VerifyApplyRequest>) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get()?;
    let mut hasher = Sha256::new();
    hasher.update(body.token.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());
    let row = EmailVerificationToken::find_valid_by_user_and_hash(&mut conn, body.user_id, &token_hash)?;
    // marcar producer como email_verified = true
    use crate::schema::producers::dsl as p;
    diesel::update(p::producers.find(body.user_id)).set(p::email_verified.eq(true)).execute(&mut conn)?;
    let _ = EmailVerificationToken::mark_used(&mut conn, row.id)?;
    info!(user_id = %body.user_id, "email_verified");
    log::info!(target: "auth", "verification_applied user_id={}", body.user_id);
    let _ = crate::models::auth_event::AuthEvent::log(
        &mut conn,
        Some(body.user_id),
        "verification_applied",
        None,
        None,
        None,
        None,
    );
    Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Email verified"})))
}

// GET (prod-friendly): acepta query ?user_id=..&token=.. y redirige a UI
#[derive(Deserialize)]
pub struct VerifyQuery { pub user_id: uuid::Uuid, pub token: String }
pub async fn verify_email_get(pool: web::Data<DbPool>, q: web::Query<VerifyQuery>, config: web::Data<AppConfig>) -> Result<HttpResponse, AppError> {
    use actix_web::http::header;
    let mut conn = pool.get()?;
    let mut hasher = Sha256::new();
    hasher.update(q.token.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());
    let row = EmailVerificationToken::find_valid_by_user_and_hash(&mut conn, q.user_id, &token_hash)?;
    use crate::schema::producers::dsl as p;
    diesel::update(p::producers.find(q.user_id)).set(p::email_verified.eq(true)).execute(&mut conn)?;
    let _ = EmailVerificationToken::mark_used(&mut conn, row.id)?;
    let redirect_url = format!("{}/verify-email?success=1", config.web_base_url);
    info!(user_id = %q.user_id, "email_verified_via_get");
    log::info!(target: "auth", "verification_applied user_id={} via=get", q.user_id);
    let _ = crate::models::auth_event::AuthEvent::log(
        &mut conn,
        Some(q.user_id),
        "verification_applied",
        None,
        None,
        None,
        Some(serde_json::json!({"via":"get"})),
    );
    Ok(HttpResponse::Found().append_header((header::LOCATION, redirect_url)).finish())
}

#[derive(Deserialize)]
pub struct ResetSendRequest { pub user_id: uuid::Uuid, pub email: Option<String> }
pub async fn send_password_reset(pool: web::Data<DbPool>, config: web::Data<AppConfig>, body: web::Json<ResetSendRequest>) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get()?;
    // Throttling básico en memoria por user_id/email
    static RESET_THROTTLE: once_cell::sync::Lazy<std::sync::Mutex<HashMap<String, (u32, i64)>>> = once_cell::sync::Lazy::new(|| std::sync::Mutex::new(HashMap::new()));
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let key = format!("reset:{}", body.user_id);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
        let mut map = RESET_THROTTLE.lock().unwrap();
        let entry = map.entry(key).or_insert((0, now));
        if now - entry.1 > 60 { *entry = (0, now); }
        if entry.0 >= 5 { return Err(AppError::Unauthorized("Too many reset requests, try later".into())); }
        entry.0 += 1;
    }
    let plain: String = rand::thread_rng().sample_iter(&Alphanumeric).take(48).map(char::from).collect();
    let _row = PasswordResetToken::create(&mut conn, body.user_id, &plain)?;
    // Auditoría: solicitud de reset
    let _ = crate::models::auth_event::AuthEvent::log(
        &mut conn,
        Some(body.user_id),
        "reset_send",
        None,
        None,
        None,
        None,
    );
    info!(user_id = %body.user_id, "password_reset_token_created");
    if let (Some(host), Some(port), Some(user), Some(pass), Some(from)) = (
        config.smtp_host.clone(),
        config.smtp_port,
        config.smtp_user.clone(),
        config.smtp_pass.clone(),
        config.mail_from.clone(),
    ) {
        let reset_url = format!("{}/reset-password?user_id={}&token={}", config.web_base_url, body.user_id, plain);
        let to = body.email.clone().unwrap_or(from.clone());
        let _ = tokio::spawn(async move {
            use lettre::{Message, SmtpTransport, Transport};
            let email = Message::builder()
                .from(from.parse().unwrap())
                .to(to.parse().unwrap())
                .subject("Kairos - Reset de Contraseña")
                .body(format!("Para resetear tu contraseña, visita: {}\nSi no funciona, copia este token: {}", reset_url, plain))
                .unwrap();
            let mailer = SmtpTransport::relay(&host).unwrap().port(port).credentials(lettre::transport::smtp::authentication::Credentials::new(user, pass)).build();
            let _ = mailer.send(&email);
        });
        Ok(HttpResponse::Accepted().json(serde_json::json!({"message": "Password reset email sent"})))
    } else {
        Ok(HttpResponse::Accepted().json(serde_json::json!({"token": plain})))
    }
}

#[derive(Deserialize)]
pub struct ResetApplyRequest { pub user_id: uuid::Uuid, pub token: String, pub new_password: String }
pub async fn reset_password(pool: web::Data<DbPool>, body: web::Json<ResetApplyRequest>) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get()?;
    let mut hasher = Sha256::new();
    hasher.update(body.token.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());
    let row = PasswordResetToken::find_valid_by_user_and_hash(&mut conn, body.user_id, &token_hash)?;
    // actualizar contraseña (Argon2id)
    use crate::schema::producers::dsl as p;
    use argon2::{Argon2, PasswordHasher};
    use argon2::password_hash::{SaltString, rand_core::OsRng};
    let salt = SaltString::generate(&mut OsRng);
    let hashed = Argon2::default().hash_password(body.new_password.as_bytes(), &salt)?.to_string();
    diesel::update(p::producers.find(body.user_id)).set(p::password_hash.eq(hashed)).execute(&mut conn)?;
    let _ = PasswordResetToken::mark_used(&mut conn, row.id)?;
    info!(user_id = %body.user_id, "password_reset_applied");
    let _ = crate::models::auth_event::AuthEvent::log(
        &mut conn,
        Some(body.user_id),
        "reset_applied",
        None,
        None,
        None,
        None,
    );
    Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Password has been reset"})))
}

pub async fn get_lot_by_code(
    pool: web::Data<DbPool>,
    code: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;
    let lot_code = code.into_inner();

    // Buscar por lot_code (no por UUID)
    let lot = lots_dsl::lots
        .filter(lots_dsl::lot_code.eq(lot_code))
        .first::<Lot>(conn)
        .map_err(|_| AppError::NotFound("Lot not found".to_string()))?;

    Ok(HttpResponse::Ok().json(lot))
}

pub async fn get_lot_events(
    pool: web::Data<DbPool>,
    lot_code: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let mut conn = pool.get()?;
    let lot_code = lot_code.into_inner();

    // Resolver el lote por lot_code
    let lot = lots_dsl::lots
        .filter(lots_dsl::lot_code.eq(lot_code))
        .first::<Lot>(&mut conn)
        .map_err(|_| AppError::NotFound("Lot not found".to_string()))?;
    
    // Obtener eventos del lot con paginación por defecto
    let (events, _total) = Event::find_by_lot(&mut conn, lot.id, 1, 10)?;
    let response = serde_json::json!({
        "lot": lot,
        "events": events
    });
    Ok(HttpResponse::Ok().json(response))
}