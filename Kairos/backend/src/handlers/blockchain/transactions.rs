//! Handlers para transacciones blockchain

use actix_web::{web, HttpResponse, Result};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::AppState;
use crate::blockchain::types::{
    BlockchainTransaction,
    LotSaleTransaction,
    TransactionType,
    TransactionStatus,
    EscrowInfo,
    EscrowStatus,
    ProductTrace,
    TraceEntry,
};

/// Request para procesar venta de lote
#[derive(Debug, Deserialize)]
pub struct LotSaleRequest {
    pub lot_id: Uuid,
    pub buyer_wallet: String,
    pub seller_wallet: String,
    pub price: f64,
    pub currency: String,
    pub terms: serde_json::Value,
}

/// Respuesta de transacción blockchain
#[derive(Debug, Serialize)]
pub struct TransactionResponse {
    pub transaction: BlockchainTransaction,
    pub success: bool,
    pub message: String,
}

/// Procesar venta de lote con transacción blockchain
pub async fn process_lot_sale(
    req: web::Json<LotSaleRequest>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    // Verificar que el servicio blockchain esté disponible
    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible"
            })));
        }
    };

    // Obtener conexión de base de datos
    let mut conn = state.pool.get().map_err(|e| {
        actix_web::error::ErrorInternalServerError(format!("Database error: {}", e))
    })?;

    // Crear datos de transacción
    let sale_data = LotSaleTransaction {
        lot_id: req.lot_id,
        buyer_wallet: req.buyer_wallet.clone(),
        seller_wallet: req.seller_wallet.clone(),
        price: req.price,
        currency: req.currency.clone(),
        terms: req.terms.clone(),
    };

    // Procesar transacción
    match blockchain_service.process_lot_sale(&mut conn, req.lot_id, sale_data).await {
        Ok(transaction) => {
            let response = TransactionResponse {
                transaction,
                success: true,
                message: "Transacción procesada exitosamente".to_string(),
            };
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            let response = TransactionResponse {
                transaction: BlockchainTransaction {
                    id: Uuid::new_v4(),
                    transaction_type: TransactionType::LotSale,
                    solana_signature: String::new(),
                    lot_id: req.lot_id,
                    buyer_wallet: Some(req.buyer_wallet.clone()),
                    seller_wallet: Some(req.seller_wallet.clone()),
                    amount: Some(req.price),
                    currency: Some(req.currency.clone()),
                    metadata: req.terms.clone(),
                    status: TransactionStatus::Failed,
                    created_at: chrono::Utc::now(),
                },
                success: false,
                message: format!("Error procesando transacción: {}", e),
            };
            Ok(HttpResponse::BadRequest().json(response))
        }
    }
}

/// Verificar estado de transacción
pub async fn verify_transaction(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let signature = path.into_inner();

    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible"
            })));
        }
    };

    match blockchain_service.verify_transaction(&signature).await {
        Ok(status) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "signature": signature,
                "status": status,
                "success": true
            })))
        }
        Err(e) => {
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "signature": signature,
                "success": false,
                "message": format!("Error verificando transacción: {}", e)
            })))
        }
    }
}

/// Transferir propiedad de lote
#[derive(Debug, Deserialize)]
pub struct TransferRequest {
    pub lot_id: Uuid,
    pub from_wallet: String,
    pub to_wallet: String,
    pub metadata: serde_json::Value,
}

pub async fn transfer_lot_ownership(
    req: web::Json<TransferRequest>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible"
            })));
        }
    };

    match blockchain_service.transfer_ownership(
        req.lot_id,
        &req.from_wallet,
        &req.to_wallet,
        req.metadata.clone(),
    ).await {
        Ok(transaction) => {
            let response = TransactionResponse {
                transaction,
                success: true,
                message: "Transferencia procesada exitosamente".to_string(),
            };
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "success": false,
                "message": format!("Error en transferencia: {}", e)
            })))
        }
    }
}

/// Request para procesar pago con escrow
#[derive(Debug, Deserialize)]
pub struct EscrowPaymentRequest {
    pub lot_id: Uuid,
    pub buyer_wallet: String,
    pub seller_wallet: String,
    pub amount: f64,
}

pub async fn process_escrow_payment(
    req: web::Json<EscrowPaymentRequest>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible"
            })));
        }
    };

    match blockchain_service.process_escrow_payment(
        req.lot_id,
        &req.buyer_wallet,
        &req.seller_wallet,
        req.amount,
    ).await {
        Ok(signature) => {
            let escrow_info = EscrowInfo {
                escrow_id: signature.clone(),
                lot_id: req.lot_id,
                buyer_wallet: req.buyer_wallet.clone(),
                seller_wallet: req.seller_wallet.clone(),
                amount: (req.amount * 1_000_000_000.0) as u64, // Convertir a lamports
                status: EscrowStatus::Funded,
                created_at: chrono::Utc::now(),
                funded_at: Some(chrono::Utc::now()),
                released_at: None,
                dispute_reason: None,
            };

            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "escrow": escrow_info,
                "signature": signature,
                "message": "Pago con escrow procesado exitosamente"
            })))
        }
        Err(e) => {
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "success": false,
                "message": format!("Error procesando pago con escrow: {}", e)
            })))
        }
    }
}

/// Request para registrar trazabilidad
#[derive(Debug, Deserialize)]
pub struct RegisterTraceRequest {
    pub product_id: String,
    pub producer_wallet: String,
    pub location: String,
    pub quality_data: String,
}

pub async fn register_product_trace(
    req: web::Json<RegisterTraceRequest>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible"
            })));
        }
    };

    match blockchain_service.register_product_trace(
        req.product_id.clone(),
        &req.producer_wallet,
        req.location.clone(),
        req.quality_data.clone(),
    ).await {
        Ok(signature) => {
            let trace_info = ProductTrace {
                product_id: req.product_id.clone(),
                producer_wallet: req.producer_wallet.clone(),
                current_location: req.location.clone(),
                quality_data: serde_json::from_str(&req.quality_data).unwrap_or(serde_json::Value::Null),
                trace_entries: vec![TraceEntry {
                    location: req.location.clone(),
                    quality_data: req.quality_data.clone(),
                    timestamp: chrono::Utc::now(),
                    recorded_by: req.producer_wallet.clone(),
                    notes: Some("Initial trace registration".to_string()),
                }],
                is_active: true,
                created_at: chrono::Utc::now(),
                last_updated: chrono::Utc::now(),
            };

            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "trace": trace_info,
                "signature": signature,
                "message": "Trazabilidad registrada exitosamente"
            })))
        }
        Err(e) => {
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "success": false,
                "message": format!("Error registrando trazabilidad: {}", e)
            })))
        }
    }
}

/// Verificar trazabilidad de producto
pub async fn verify_product_trace(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let product_id = path.into_inner();

    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible"
            })));
        }
    };

    match blockchain_service.verify_product_trace(product_id.clone()).await {
        Ok(trace_data) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "product_id": product_id,
                "trace_data": trace_data
            })))
        }
        Err(e) => {
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "success": false,
                "product_id": product_id,
                "message": format!("Error verificando trazabilidad: {}", e)
            })))
        }
    }
}

/// Verificar QR con datos blockchain
#[derive(Debug, Deserialize)]
pub struct VerifyQrRequest {
    pub qr_data: String,
}

pub async fn verify_qr_blockchain(
    req: web::Json<VerifyQrRequest>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible"
            })));
        }
    };

    match blockchain_service.verify_qr_blockchain(&req.qr_data).await {
        Ok(is_valid) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "qr_data": req.qr_data,
                "is_valid": is_valid,
                "message": if is_valid { "QR válido y verificado en blockchain" } else { "QR inválido o no encontrado en blockchain" }
            })))
        }
        Err(e) => {
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "success": false,
                "qr_data": req.qr_data,
                "is_valid": false,
                "message": format!("Error verificando QR: {}", e)
            })))
        }
    }
}

/// Obtener historial de transacciones de wallet
pub async fn get_wallet_transaction_history(
    path: web::Path<String>,
    query: web::Query<std::collections::HashMap<String, String>>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let wallet_address = path.into_inner();
    let limit = query.get("limit")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(50);

    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible"
            })));
        }
    };

    match blockchain_service.get_transaction_history(&wallet_address, Some(limit)).await {
        Ok(transactions) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "wallet_address": wallet_address,
                "transactions": transactions,
                "count": transactions.len()
            })))
        }
        Err(e) => {
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "success": false,
                "wallet_address": wallet_address,
                "message": format!("Error obteniendo historial: {}", e)
            })))
        }
    }
}

/// Obtener estado de contratos inteligentes
pub async fn get_contract_status(
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible"
            })));
        }
    };

    match blockchain_service.get_contract_status().await {
        Ok(status) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "contracts": status
            })))
        }
        Err(e) => {
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error obteniendo estado de contratos: {}", e)
            })))
        }
    }
}

/// Obtener transacciones del usuario actual
pub async fn get_user_transactions(
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    // En una implementación real, obtendríamos la wallet del usuario desde el contexto de autenticación
    // Por ahora, usamos una wallet de ejemplo
    let user_wallet = "user_wallet_placeholder";

    let blockchain_service = match &state.blockchain_service {
        Some(service) => service,
        None => {
            return Ok(HttpResponse::ServiceUnavailable().json(serde_json::json!({
                "success": false,
                "message": "Servicio blockchain no disponible"
            })));
        }
    };

    match blockchain_service.get_transaction_history(&user_wallet, Some(20)).await {
        Ok(transactions) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "user_wallet": user_wallet,
                "transactions": transactions,
                "total_count": transactions.len(),
                "message": "Transacciones obtenidas exitosamente"
            })))
        }
        Err(e) => {
            log::error!("Error obteniendo transacciones del usuario: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error obteniendo transacciones: {}", e),
                "transactions": [],
                "total_count": 0
            })))
        }
    }
}
