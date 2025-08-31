use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use argon2::{Argon2, PasswordHasher};
use argon2::password_hash::{SaltString, rand_core::OsRng};

use crate::{
    auth::jwt::create_token,
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::producer::{NewProducer, Producer},
    schemas::auth::{LoginRequest, RegisterRequest},
};

pub async fn register(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<RegisterRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    // Verificar si el email ya está registrado
    if Producer::find_by_email(conn, &request.email).is_ok() {
        return Err(AppError::BadRequest("Email already registered".into()));
    }

    // Crear hash de contraseña con Argon2
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(request.password.as_bytes(), &salt)?
        .to_string();

    // Crear nuevo productor
    let new_producer = NewProducer {
        email: request.email.clone(),
        password_hash,
        name: request.name.clone(),
        phone: request.phone.clone(),
        address: request.address.clone(),
        company_name: request.company_name.clone(),
        company_description: request.company_description.clone(),
    };

    let producer = Producer::create(conn, new_producer)?;

    // Generar token JWT
    let token = create_token(&producer.id.to_string(), &producer.email, "producer", &config.jwt_secret)?;

    Ok(HttpResponse::Created().json(json!({
        "token": token.access_token,
        "producer": producer
    })))
}

pub async fn login(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    // Buscar productor por email
    let producer = Producer::find_by_email(conn, &request.email)?;

    // Verificar contraseña
    if !bcrypt::verify(&request.password, &producer.password_hash)? {
        return Err(AppError::Unauthorized("Invalid credentials".into()));
    }

    // Generar token JWT
    let token = create_token(&producer.id.to_string(), &producer.email, "producer", &config.jwt_secret)?;

    Ok(HttpResponse::Ok().json(json!({
        "token": token.access_token,
        "producer": producer
    })))
} 