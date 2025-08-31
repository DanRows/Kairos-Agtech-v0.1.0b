pub mod handlers;
pub mod jwt;
pub mod middleware;

use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use serde::{Deserialize, Serialize};
use crate::config::AppConfig;
use crate::errors::AppError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
}

// Nota: verificar tokens de manera estricta con verify_token_strict

pub fn verify_token_strict(token: &str, config: &AppConfig) -> Result<jwt::Claims, AppError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_nbf = false;
    // Asegurar validación consistente de audiencia
    #[allow(deprecated)]
    {
        // jsonwebtoken v9 mantiene API de audience a través de setters
        validation.set_audience(&[config.jwt_audience.clone()]);
    }
    let data = decode::<jwt::Claims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_ref()),
        &validation,
    ).map_err(|e| AppError::Unauthorized(format!("Token verification failed: {}", e)))?;
    jwt::validate_claims(&data.claims, config)?;
    Ok(data.claims)
}