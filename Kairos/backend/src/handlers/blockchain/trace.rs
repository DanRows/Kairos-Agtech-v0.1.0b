//! Handlers para operaciones de trazabilidad con Kairos
//!
//! Estos endpoints manejan la trazabilidad y verificación de productos agrícolas

use actix_web::{web, HttpResponse, Result};
use serde::{Deserialize, Serialize};
use crate::blockchain::{SolanaClient, AgriculturalEventData, TraceVerificationResult};
use crate::config::AppConfig;
use crate::errors::AppError;

/// Request para registrar evento agrícola
#[derive(Debug, Deserialize)]
pub struct LogAgriculturalEventRequest {
    pub lot_id: String,
    pub producer_wallet: String,
    pub event_type: String,
    pub description: String,
    pub location: String,
    pub metadata: serde_json::Value,
}

/// Request para verificar trazabilidad
#[derive(Debug, Deserialize)]
pub struct VerifyTraceRequest {
    pub lot_id: String,
    pub producer_wallet: String,
}

/// Respuesta de logging de evento
#[derive(Debug, Serialize)]
pub struct LogEventResponse {
    pub success: bool,
    pub event: Option<serde_json::Value>,
    pub message: String,
    pub transaction_url: Option<String>,
}

/// Respuesta de verificación de trazabilidad
#[derive(Debug, Serialize)]
pub struct VerifyTraceResponse {
    pub success: bool,
    pub verification: Option<TraceVerificationResult>,
    pub message: String,
    pub blockchain_url: Option<String>,
}

/// Registrar evento agrícola en blockchain
pub async fn log_agricultural_event(
    req: web::Json<LogAgriculturalEventRequest>,
    _solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // Validar datos de entrada
    if req.lot_id.is_empty() || req.producer_wallet.is_empty() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "lot_id y producer_wallet son requeridos"
        })));
    }

    // Validar formato de wallet (simplificada)
    if req.producer_wallet.len() < 32 {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "Formato de wallet inválido"
        })));
    }

    // Preparar datos para el cliente de Solana
    let event_data = AgriculturalEventData {
        lot_id: req.lot_id.clone(),
        producer_wallet: req.producer_wallet.clone(),
        event_type: req.event_type.clone(),
        description: req.description.clone(),
        location: req.location.clone(),
        metadata: req.metadata.clone(),
    };

    // Simular registro de evento (por ahora)
    match Ok::<(), Box<dyn std::error::Error>>(()) {
        Ok(_) => {
            let transaction_url = Some(format!("https://explorer.solana.com/tx/simulated_tx_{}?cluster=devnet", req.lot_id));

            // Usar event_data para enriquecer la respuesta
            let event_response = serde_json::json!({
                "event_id": format!("event_{}_{}", event_data.lot_id, chrono::Utc::now().timestamp()),
                "lot_id": event_data.lot_id,
                "event_type": event_data.event_type,
                "description": event_data.description,
                "location": event_data.location,
                "producer_wallet": event_data.producer_wallet,
                "metadata_size": event_data.metadata.as_object().map(|m| m.len()).unwrap_or(0),
                "logged_at": chrono::Utc::now().to_rfc3339(),
                "status": "confirmed"
            });

            let response = LogEventResponse {
                success: true,
                event: Some(event_response),
                message: "Evento registrado exitosamente".to_string(),
                transaction_url,
            };

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            let response = LogEventResponse {
                success: false,
                event: None,
                message: format!("Error registrando evento: {}", e),
                transaction_url: None,
            };

            Ok(HttpResponse::InternalServerError().json(response))
        }
    }
}

/// Verificar trazabilidad de un lote
pub async fn verify_lot_trace(
    req: web::Json<VerifyTraceRequest>,
    _solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // Validar datos de entrada
    if req.lot_id.is_empty() || req.producer_wallet.is_empty() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "lot_id y producer_wallet son requeridos"
        })));
    }

    // Validar formato de wallet (simplificada)
    if req.producer_wallet.len() < 32 {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "Formato de wallet inválido"
        })));
    }

    // Simular verificación de trazabilidad
    match Ok::<(), Box<dyn std::error::Error>>(()) {
        Ok(_) => {
            // Simular resultado de verificación
            let mock_result = crate::blockchain::TraceVerificationResult {
                lot_id: req.lot_id.clone(),
                exists: true,
                is_valid: true,
                producer_wallet: req.producer_wallet.clone(),
                trace_account: format!("trace_account_{}", req.lot_id),
                nft_mint: Some(format!("nft_mint_{}", req.lot_id)),
                event_count: 5,
                last_verified: chrono::Utc::now(),
            };

            let blockchain_url = if mock_result.exists {
                Some(format!("https://explorer.solana.com/address/{}?cluster=devnet", mock_result.trace_account))
            } else {
                None
            };

            let response = VerifyTraceResponse {
                success: true,
                verification: Some(mock_result),
                message: "Verificación completada".to_string(),
                blockchain_url,
            };

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            let response = VerifyTraceResponse {
                success: false,
                verification: None,
                message: format!("Error verificando trazabilidad: {}", e),
                blockchain_url: None,
            };

            Ok(HttpResponse::InternalServerError().json(response))
        }
    }
}

/// Obtener eventos de trazabilidad de un lote
pub async fn get_lot_trace_events(
    path: web::Path<String>,
    _solana_client: web::Data<SolanaClient>,
) -> Result<HttpResponse, AppError> {
    let lot_id = path.into_inner();

    // Aquí iría la lógica para obtener eventos de trazabilidad
    // Por ahora, retornamos eventos simulados

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "lot_id": lot_id,
        "events": [
            {
                "event_id": "event_001",
                "event_type": "PLANTING",
                "description": "Siembra inicial del lote",
                "location": "Campo A, Sector 1",
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "producer_wallet": "simulated_wallet",
                "metadata": {
                    "variety": "Roma Tomatoes",
                    "area_hectares": 2.5
                }
            },
            {
                "event_id": "event_002",
                "event_type": "FERTILIZER_APPLICATION",
                "description": "Aplicación de fertilizante orgánico",
                "location": "Campo A, Sector 1",
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "producer_wallet": "simulated_wallet",
                "metadata": {
                    "fertilizer_type": "Compost",
                    "quantity_kg": 500
                }
            },
            {
                "event_id": "event_003",
                "event_type": "HARVEST",
                "description": "Cosecha completada",
                "location": "Campo A, Sector 1",
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "producer_wallet": "simulated_wallet",
                "metadata": {
                    "quantity_harvested": 850,
                    "unit": "kg",
                    "quality_grade": "A"
                }
            }
        ],
        "total_events": 3,
        "trace_verified": true
    })))
}

/// Obtener trazabilidad completa de un lote (API pública)
pub async fn get_public_lot_trace(
    path: web::Path<String>,
    _solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    let lot_id = path.into_inner();

    // Aquí iría la lógica para obtener trazabilidad completa
    // Por ahora, retornamos datos simulados

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "lot_id": lot_id,
        "blockchain_info": {
            "trace_account": format!("trace_account_{}", lot_id),
            "nft_mint": format!("nft_mint_{}", lot_id),
            "is_verified": true,
            "blockchain_url": format!("https://explorer.solana.com/address/trace_account_{}?cluster=devnet", lot_id)
        },
        "lot_info": {
            "producer_wallet": "simulated_producer_wallet",
            "crop_type": "Tomatoes",
            "farm_location": "Finca El Paraíso, Valle del Cauca",
            "harvest_date": chrono::Utc::now().to_rfc3339(),
            "quantity": 850,
            "unit": "kg",
            "quality_grade": "A"
        },
        "events": [
            {
                "event_type": "PLANTING",
                "description": "Siembra inicial del lote",
                "location": "Campo A, Sector 1",
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "verified": true
            },
            {
                "event_type": "FERTILIZER_APPLICATION",
                "description": "Aplicación de fertilizante orgánico",
                "location": "Campo A, Sector 1",
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "verified": true
            },
            {
                "event_type": "HARVEST",
                "description": "Cosecha completada",
                "location": "Campo A, Sector 1",
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "verified": true
            }
        ],
        "verification_status": "VERIFIED",
        "last_updated": chrono::Utc::now().to_rfc3339()
    })))
}
