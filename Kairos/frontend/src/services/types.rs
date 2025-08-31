// Tipos comunes de respuesta API
// Este módulo puede expandirse en el futuro con estructuras de respuesta comunes

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct ApiError {
    pub error: String,
    pub message: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ApiResponse<T> {
    pub data: Option<T>,
    pub error: Option<String>,
    pub success: bool,
}
