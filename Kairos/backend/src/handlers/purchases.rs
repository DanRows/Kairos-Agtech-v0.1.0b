use actix_web::HttpResponse;
use crate::errors::AppError;

// Skeleton mínimo para Fase 1 (RBAC)
pub async fn create_purchase() -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Created().json(serde_json::json!({
        "message": "skeleton create_purchase"
    })))
}

pub async fn list_purchases() -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "purchases": [],
        "message": "skeleton list_purchases"
    })))
}