use crate::types::error::AppError;
use crate::services::set_flash;

pub fn use_error_handler() -> impl Fn(AppError) + Clone {
    move |error: AppError| {
        // Log para debug
        web_sys::console::error_1(&format!("Error [{}]: {}", error.kind(), error.message()).into());
        
        // Mostrar al usuario via flash message
        set_flash("error", error.message());
    }
}

// Funciones helper para crear errores comunes
pub fn network_error(msg: impl Into<String>) -> AppError {
    AppError::NetworkError(msg.into())
}

pub fn parse_error(msg: impl Into<String>) -> AppError {
    AppError::ParseError(msg.into())
}

pub fn auth_error(msg: impl Into<String>) -> AppError {
    AppError::AuthError(msg.into())
}

pub fn validation_error(msg: impl Into<String>) -> AppError {
    AppError::ValidationError(msg.into())
}

pub fn unknown_error(msg: impl Into<String>) -> AppError {
    AppError::UnknownError(msg.into())
}
