use actix_web::{web, HttpResponse};
use uuid::Uuid;
use crate::errors::AppError;

// Skeleton mínimo para Fase 1 (RBAC): solo retorna JSON de prueba.
// En Fase 2 se integrará con modelos reales.

pub async fn list_shipments() -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "shipments": [],
        "message": "skeleton list_shipments"
    })))
}

pub async fn get_shipment(id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "id": id.into_inner(),
        "message": "skeleton get_shipment"
    })))
}

pub async fn update_shipment(id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "id": id.into_inner(),
        "message": "skeleton update_shipment"
    })))
}