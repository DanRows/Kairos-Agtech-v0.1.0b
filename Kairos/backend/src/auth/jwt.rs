use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use chrono::Utc;
use crate::errors::AppError;
use uuid::Uuid;
use std::time::{SystemTime, UNIX_EPOCH};
use kairos_common::TokenResponse;
use crate::config::AppConfig;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: Uuid,
    pub exp: i64,
    pub iat: i64,
    pub iss: String,
    pub aud: String,
    pub jti: String,
    pub role: String,
}

pub fn create_token(
    user_id: &str,
    _email: &str,
    role: &str,
    config: &AppConfig,
) -> Result<TokenResponse, AppError> {
    let expiration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64 + config.jwt_expiration; // segundos desde env

    let claims = Claims {
        sub: Uuid::parse_str(user_id)?,
        exp: expiration,
        iat: Utc::now().timestamp(),
        iss: config.jwt_issuer.clone(),
        aud: config.jwt_audience.clone(),
        jti: Uuid::new_v4().to_string(),
        role: role.to_string(),
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_ref()),
    )
    .map_err(|e| AppError::JwtError(e))?;

    Ok(TokenResponse {
        access_token: token,
        token_type: "Bearer".to_string(),
        expires_in: config.jwt_expiration as i64,
    })
}

pub fn validate_claims(claims: &Claims, config: &AppConfig) -> Result<(), AppError> {
    if claims.iss != config.jwt_issuer {
        return Err(AppError::Unauthorized("Invalid issuer".to_string()));
    }
    if claims.aud != config.jwt_audience {
        return Err(AppError::Unauthorized("Invalid audience".to_string()));
    }
    Ok(())
}