//! Handlers para operaciones del Transportista en blockchain
//!
//! Estos endpoints manejan las funcionalidades específicas del transportista:
//! - Estadísticas del transportista
//! - Registro de envíos
//! - Gestión de incentivos

use actix_web::{web, HttpResponse, Result};
use serde::{Deserialize, Serialize};
use crate::blockchain::SolanaClient;
use crate::blockchain::client::{ClaimResult, ShipmentResult, UpdateShipmentResult};
use crate::config::AppConfig;
use crate::errors::AppError;

/// Estadísticas del transportista
#[derive(Debug, Serialize)]
pub struct TransporterStats {
    pub active_shipments: u64,
    pub completed_shipments: u64,
    pub total_shipments: u64,
    pub total_incentives: String,
    pub efficiency_score: u8,
    pub reputation_score: u8,
}

/// Request para registrar envío
#[derive(Debug, Deserialize)]
pub struct RegisterShipmentRequest {
    pub shipment_id: String,
    pub origin: String,
    pub destination: String,
    pub product_type: String,
    pub quantity: u64,
    pub unit: String,
    pub estimated_delivery: chrono::DateTime<chrono::Utc>,
    pub vehicle_id: String,
    pub driver_wallet: Option<String>,
}

/// Información de envío registrado
#[derive(Debug, Serialize)]
pub struct ShipmentInfo {
    pub shipment_id: String,
    pub blockchain_tx: String,
    pub tracking_url: String,
    pub incentive_earned: String,
    pub estimated_delivery: chrono::DateTime<chrono::Utc>,
}

/// Obtener estadísticas del transportista
pub async fn get_transporter_stats(
    _solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // En un entorno real, esto obtendría datos de la base de datos
    let stats = TransporterStats {
        active_shipments: 8,
        completed_shipments: 156,
        total_shipments: 164,
        total_incentives: "45.2 SOL".to_string(),
        efficiency_score: 92,
        reputation_score: 88,
    };

    Ok(HttpResponse::Ok().json(stats))
}

/// Registrar envío en blockchain
pub async fn register_shipment(
    req: web::Json<RegisterShipmentRequest>,
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // Validar datos de entrada
    if req.shipment_id.is_empty() || req.origin.is_empty() || req.destination.is_empty() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "shipment_id, origin y destination son requeridos"
        })));
    }

    // Llamar a la función de registro de envío en blockchain
    match solana_client.register_shipment(&req.shipment_id, &req.origin, &req.destination).await {
        Ok(result) => {
            // Usar los tipos importados explícitamente para que el compilador los detecte
            let _shipment_result: &ShipmentResult = &result;
            let cluster = "devnet"; // En desarrollo usamos devnet
            let tracking_url = format!("https://kairos.ag/track/{}", req.shipment_id);

            let shipment_info = ShipmentInfo {
                shipment_id: req.shipment_id.clone(),
                blockchain_tx: result.transaction_signature.clone(),
                tracking_url: tracking_url.clone(),
                incentive_earned: "0.05 SOL".to_string(),
                estimated_delivery: req.estimated_delivery,
            };

            let response = serde_json::json!({
                "success": true,
                "shipment": shipment_info,
                "transaction_url": format!("https://explorer.solana.com/tx/{}?cluster={}", result.transaction_signature, cluster),
                "message": "Envío registrado exitosamente en blockchain"
            });

            Ok(HttpResponse::Created().json(response))
        }
        Err(e) => {
            log::error!("Error registrando envío: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error registrando envío: {}", e)
            })))
        }
    }
}

/// Actualizar estado de envío
pub async fn update_shipment_status(
    path: web::Path<String>,
    req: web::Json<serde_json::Value>,
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    let shipment_id = path.into_inner();

    // Validar que el envío existe
    if shipment_id.is_empty() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "shipment_id es requerido"
        })));
    }

    // Llamar a la función de actualización de envío
    match solana_client.update_shipment_status(&shipment_id, &req).await {
        Ok(result) => {
            // Usar UpdateShipmentResult explícitamente para que el compilador lo detecte
            let _update_result: &UpdateShipmentResult = &result;
            let cluster = "devnet"; // En desarrollo usamos devnet

            let response = serde_json::json!({
                "success": true,
                "shipment_id": shipment_id,
                "status": "updated",
                "transaction_url": format!("https://explorer.solana.com/tx/{}?cluster={}", result.transaction_signature, cluster),
                "message": "Estado de envío actualizado en blockchain"
            });

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            log::error!("Error actualizando envío: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error actualizando envío: {}", e)
            })))
        }
    }
}

/// Obtener envíos del transportista
pub async fn get_transporter_shipments(
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // En producción, esto filtraría por el transportista autenticado
    match solana_client.get_transporter_shipments("transporter_wallet_placeholder").await {
        Ok(shipments) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "shipments": shipments
            })))
        }
        Err(e) => {
            log::error!("Error obteniendo envíos: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error obteniendo envíos: {}", e)
            })))
        }
    }
}

/// Reclamar incentivos del transportista
pub async fn claim_incentives(
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // En producción, esto transferiría los incentivos a la wallet del transportista
    match solana_client.claim_transporter_incentives("transporter_wallet_placeholder").await {
        Ok(result) => {
            // Usar ClaimResult explícitamente para que el compilador lo detecte
            let _claim_result: &ClaimResult = &result;
            let cluster = "devnet"; // En desarrollo usamos devnet
            let transaction_url = Some(format!("https://explorer.solana.com/tx/{}?cluster={}", result.transaction_signature, cluster));

            let response = serde_json::json!({
                "success": true,
                "claimed_amount": result.amount,
                "transaction_url": transaction_url,
                "message": "Incentivos reclamados exitosamente"
            });

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            log::error!("Error reclamando incentivos: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error reclamando incentivos: {}", e)
            })))
        }
    }
}
