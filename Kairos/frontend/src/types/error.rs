use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AppError {
    NetworkError(String),
    ParseError(String), 
    AuthError(String),
    ValidationError(String),
    UnknownError(String),
}

impl AppError {
    pub fn message(&self) -> &str {
        match self {
            AppError::NetworkError(msg) => msg,
            AppError::ParseError(msg) => msg,
            AppError::AuthError(msg) => msg,
            AppError::ValidationError(msg) => msg,
            AppError::UnknownError(msg) => msg,
        }
    }
    
    pub fn kind(&self) -> &'static str {
        match self {
            AppError::NetworkError(_) => "network",
            AppError::ParseError(_) => "parse", 
            AppError::AuthError(_) => "auth",
            AppError::ValidationError(_) => "validation",
            AppError::UnknownError(_) => "unknown",
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl std::error::Error for AppError {}

pub type AppResult<T> = Result<T, AppError>;
