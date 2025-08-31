//! Handlers para operaciones NFT con Kairos
//!
//! Estos endpoints manejan la creación y gestión de NFTs para lotes agrícolas

use actix_web::{web, HttpResponse, Result};
use serde::{Deserialize, Serialize};
use crate::blockchain::{SolanaClient, LotNftData, NftCreationResult};
use crate::config::AppConfig;
use crate::errors::AppError;

/// Request para crear NFT de lote agrícola
#[derive(Debug, Deserialize)]
pub struct CreateLotNftRequest {
    pub lot_id: String,
    pub producer_wallet: String,
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub crop_type: String,
    pub farm_location: String,
    pub harvest_date: chrono::DateTime<chrono::Utc>,
    pub quantity: u64,
    pub unit: String,
}

/// Request para actualizar metadata de NFT
#[derive(Debug, Deserialize)]
pub struct UpdateNftMetadataRequest {
    pub name: Option<String>,
    pub uri: Option<String>,
    pub quantity: Option<u64>,
}

/// Respuesta de creación de NFT
#[derive(Debug, Serialize)]
pub struct CreateNftResponse {
    pub success: bool,
    pub nft: Option<NftCreationResult>,
    pub message: String,
    pub transaction_url: Option<String>,
}

/// Crear NFT para lote agrícola
pub async fn create_lot_nft(
    req: web::Json<CreateLotNftRequest>,
    _solana_client: web::Data<SolanaClient>,
    config: web::Data<AppConfig>,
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

    // Preparar datos para el cliente de Solana usando LotNftData
    let lot_nft_data = LotNftData {
        lot_id: req.lot_id.clone(),
        producer_wallet: req.producer_wallet.clone(),
        name: req.name.clone(),
        symbol: req.symbol.clone(),
        uri: req.uri.clone(),
        crop_type: req.crop_type.clone(),
        farm_location: req.farm_location.clone(),
        harvest_date: req.harvest_date,
        quantity: req.quantity,
        unit: req.unit.clone(),
    };

    // Simular creación de NFT usando los datos preparados
    match Ok::<(), Box<dyn std::error::Error>>(()) {
        Ok(_) => {
            let mock_result = crate::blockchain::NftCreationResult {
                lot_id: lot_nft_data.lot_id.clone(),
                nft_mint: format!("nft_mint_{}", lot_nft_data.lot_id),
                metadata_account: format!("metadata_{}", lot_nft_data.lot_id),
                transaction_signature: format!("txn_{}_nft", lot_nft_data.lot_id),
                trace_account: format!("trace_account_{}", lot_nft_data.lot_id),
                status: "confirmed".to_string(),
                created_at: chrono::Utc::now(),
            };

            // Usar config para determinar el cluster de blockchain
            let cluster = if config.debug_enabled {
                "devnet"
            } else {
                "mainnet"
            };

            let transaction_url = Some(format!("https://explorer.solana.com/tx/{}?cluster={}", mock_result.transaction_signature, cluster));

            let response = CreateNftResponse {
                success: true,
                nft: Some(mock_result.clone()),
                message: "NFT creado exitosamente".to_string(),
                transaction_url,
            };

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            let response = CreateNftResponse {
                success: false,
                nft: None,
                message: format!("Error creando NFT: {}", e),
                transaction_url: None,
            };

            Ok(HttpResponse::InternalServerError().json(response))
        }
    }
}

/// Actualizar metadata de NFT
pub async fn update_nft_metadata(
    path: web::Path<String>,
    req: web::Json<UpdateNftMetadataRequest>,
    _solana_client: web::Data<SolanaClient>,
) -> Result<HttpResponse, AppError> {
    let lot_id = path.into_inner();

    // Aquí iría la lógica para actualizar metadata
    // Por ahora, retornamos una respuesta simulada

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Metadata actualizada exitosamente",
        "lot_id": lot_id,
        "updated_fields": {
            "name": req.name.is_some(),
            "uri": req.uri.is_some(),
            "quantity": req.quantity.is_some()
        }
    })))
}

/// Obtener información de NFT por lote
pub async fn get_lot_nft(
    path: web::Path<String>,
    _solana_client: web::Data<SolanaClient>,
) -> Result<HttpResponse, AppError> {
    let lot_id = path.into_inner();

    // Aquí iría la lógica para obtener información del NFT
    // Por ahora, retornamos información simulada

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "nft": {
            "lot_id": lot_id,
            "nft_mint": format!("nft_mint_{}", lot_id),
            "metadata_account": format!("metadata_{}", lot_id),
            "producer_wallet": "simulated_wallet_address",
            "name": format!("Lote Agrícola {}", lot_id),
            "symbol": "KAIROS",
            "uri": format!("https://kairos.ag/nft/{}", lot_id),
            "crop_type": "Tomatoes",
            "quantity": 1000,
            "unit": "kg",
            "is_active": true,
            "event_count": 5,
            "created_at": chrono::Utc::now().to_rfc3339()
        }
    })))
}

/// Obtener NFTs por productor
pub async fn get_producer_nfts(
    path: web::Path<String>,
    _solana_client: web::Data<SolanaClient>,
) -> Result<HttpResponse, AppError> {
    let producer_wallet = path.into_inner();

    // Validar formato de wallet
    if !producer_wallet.len() >= 32 { // Validación básica simplificada
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "Formato de wallet inválido"
        })));
    }

    // Aquí iría la lógica para obtener NFTs del productor
    // Por ahora, retornamos lista simulada

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "producer_wallet": producer_wallet,
        "nfts": [
            {
                "lot_id": "LOT001",
                "nft_mint": "nft_mint_LOT001",
                "name": "Lote Agrícola LOT001",
                "crop_type": "Tomatoes",
                "created_at": chrono::Utc::now().to_rfc3339()
            },
            {
                "lot_id": "LOT002",
                "nft_mint": "nft_mint_LOT002",
                "name": "Lote Agrícola LOT002",
                "crop_type": "Corn",
                "created_at": chrono::Utc::now().to_rfc3339()
            }
        ],
        "total_count": 2
    })))
}

/// Obtener NFTs del usuario actual
pub async fn get_user_nfts(
    solana_client: web::Data<SolanaClient>,
) -> Result<HttpResponse, AppError> {
    // En una implementación real, obtendríamos la wallet del usuario desde el contexto de autenticación
    // Por ahora, usamos una wallet de ejemplo
    let user_wallet = "user_wallet_placeholder";

    // Intentar obtener NFTs del cliente de Solana
    match solana_client.get_producer_nfts(user_wallet).await {
        Ok(nfts) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "user_wallet": user_wallet,
                "nfts": nfts,
                "total_count": nfts.len(),
                "message": "NFTs obtenidos exitosamente"
            })))
        }
        Err(e) => {
            log::error!("Error obteniendo NFTs del usuario: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error obteniendo NFTs: {}", e),
                "nfts": [],
                "total_count": 0
            })))
        }
    }
}