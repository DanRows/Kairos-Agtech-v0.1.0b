//! Handlers para información de red blockchain

use actix_web::{web, HttpResponse, Result};
use crate::AppState;

/// Obtener estado de la red blockchain
pub async fn get_network_status(
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible",
                "available": false
            })));
        }
    };

    match blockchain_service.get_network_status().await {
        Ok(network_info) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "network": network_info,
                "success": true,
                "available": true
            })))
        }
        Err(e) => {
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "success": false,
                "message": format!("Error obteniendo estado de red: {}", e),
                "available": false
            })))
        }
    }
}

/// Health check específico para blockchain
pub async fn blockchain_health_check(
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let is_available = state.blockchain_service.is_some();

    if !is_available {
        return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
            "status": "unavailable",
            "message": "Servicio blockchain no configurado",
            "blockchain_enabled": false
        })));
    }

    let blockchain_service = state.blockchain_service.as_ref().unwrap();

    // Intentar una operación simple para verificar conectividad
    match blockchain_service.get_network_status().await {
        Ok(_) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "status": "healthy",
                "message": "Servicio blockchain operativo",
                "blockchain_enabled": true
            })))
        }
        Err(e) => {
            Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "status": "degraded",
                "message": format!("Servicio blockchain con problemas: {}", e),
                "blockchain_enabled": true
            })))
        }
    }
}

/// Información sobre capacidades blockchain
pub async fn get_blockchain_capabilities(
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let blockchain_available = state.blockchain_service.is_some();

    let capabilities = serde_json::json!({
        "blockchain_available": blockchain_available,
        "supported_operations": {
            "lot_sales": blockchain_available,
            "ownership_transfers": blockchain_available,
            "wallet_validation": blockchain_available,
            "transaction_verification": blockchain_available,
            "network_monitoring": blockchain_available
        },
        "features": {
            "off_chain_operations": true,  // Siempre disponible
            "hybrid_mode": blockchain_available,  // Modo híbrido cuando blockchain está disponible
            "qr_integration": true,  // Siempre disponible
            "public_verification": true  // Siempre disponible
        },
        "network": if blockchain_available { serde_json::Value::String("solana".to_string()) } else { serde_json::Value::Null },
        "mode": if blockchain_available { "hybrid" } else { "off-chain" }
    });

    Ok(HttpResponse::Ok().json(capabilities))
}
