use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiration: i64,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub server_host: String,
    pub server_port: u16,
    // Frontend base URL para enlaces de verificación/reset
    pub web_base_url: String,
    // Refresh token config
    pub refresh_cookie_name: String,
    pub refresh_ttl_days: i64,
    pub enable_refresh_cookie: bool,
    // Cookies seguras bajo HTTPS
    pub cookie_secure: bool,
    // Email/Mailer
    pub smtp_host: Option<String>,
    pub smtp_port: Option<u16>,
    pub smtp_user: Option<String>,
    pub smtp_pass: Option<String>,
    pub mail_from: Option<String>,
    // Dev helpers
    pub auto_verify_on_register: bool,
    pub auto_approve_on_register: bool,
    // Debug/Tracing flags
    pub debug_enabled: bool,
    pub debug_routing: bool,
    pub trace_auth: bool,
    pub trace_sql: bool,
    pub log_format: String,
    // Blockchain configuration
    pub solana_rpc_url: String,
    pub solana_program_id: String,
    pub solana_dev_mode: bool,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            jwt_expiration: env::var("JWT_EXPIRATION")
                .unwrap_or_else(|_| "86400".to_string())
                .parse()
                .expect("JWT_EXPIRATION must be a number"),
            jwt_issuer: env::var("JWT_ISS").unwrap_or_else(|_| "kairos.local".to_string()),
            jwt_audience: env::var("JWT_AUD").unwrap_or_else(|_| "kairos.frontend".to_string()),
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            server_port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .expect("SERVER_PORT must be a number"),
            web_base_url: env::var("WEB_BASE_URL").unwrap_or_else(|_| "http://localhost:8082".to_string()),
            refresh_cookie_name: env::var("REFRESH_COOKIE_NAME").unwrap_or_else(|_| "refresh_token".to_string()),
            refresh_ttl_days: env::var("REFRESH_TTL_DAYS").unwrap_or_else(|_| "30".to_string()).parse().unwrap_or(30),
            enable_refresh_cookie: env::var("ENABLE_REFRESH_COOKIE").unwrap_or_else(|_| "0".to_string()) == "1",
            cookie_secure: env::var("COOKIE_SECURE").unwrap_or_else(|_| {
                // fallback: deducir por WEB_BASE_URL
                env::var("WEB_BASE_URL").unwrap_or_default().starts_with("https://").then_some("1").unwrap_or("0").to_string()
            }) == "1",
            smtp_host: env::var("SMTP_HOST").ok(),
            smtp_port: env::var("SMTP_PORT").ok().and_then(|s| s.parse().ok()),
            smtp_user: env::var("SMTP_USER").ok(),
            smtp_pass: env::var("SMTP_PASS").ok(),
            mail_from: env::var("MAIL_FROM").ok(),
            auto_verify_on_register: env::var("AUTO_VERIFY_ON_REGISTER").unwrap_or_else(|_| "1".to_string()) == "1",
            auto_approve_on_register: env::var("AUTO_APPROVE_ON_REGISTER").unwrap_or_else(|_| "1".to_string()) == "1",
            debug_enabled: env::var("DEBUG_ENABLED").unwrap_or_else(|_| "0".to_string()) == "1",
            debug_routing: env::var("DEBUG_ROUTING").unwrap_or_else(|_| "0".to_string()) == "1",
            trace_auth: env::var("TRACE_AUTH").unwrap_or_else(|_| "0".to_string()) == "1",
            trace_sql: env::var("TRACE_SQL").unwrap_or_else(|_| "0".to_string()) == "1",
            log_format: env::var("LOG_FORMAT").unwrap_or_else(|_| "text".to_string()),
            // Blockchain configuration
            solana_rpc_url: env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "https://api.devnet.solana.com".to_string()),
            solana_program_id: env::var("SOLANA_PROGRAM_ID").unwrap_or_else(|_| "KaiAgroTrace11111111111111111111111111111111".to_string()),
            solana_dev_mode: env::var("SOLANA_DEV_MODE").unwrap_or_else(|_| "1".to_string()) == "1",
        }
    }
} 