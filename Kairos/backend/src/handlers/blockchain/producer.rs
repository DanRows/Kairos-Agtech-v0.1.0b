//! Handlers para operaciones del Productor en blockchain
//!
//! Estos endpoints manejan las funcionalidades específicas del productor:
//! - Estadísticas del productor
//! - Creación de NFTs para lotes
//! - Gestión de trazabilidad

use actix_web::{web, HttpResponse, Result};
use serde::{Deserialize, Serialize};
use crate::blockchain::{SolanaClient, LotNftData};
use crate::config::AppConfig;
use crate::errors::AppError;

/// Estadísticas del productor
#[derive(Debug, Serialize)]
pub struct ProducerStats {
    pub total_lots: u64,
    pub total_nfts: u64,
    pub active_lots: u64,
    pub total_rewards: String,
    pub wallet_balance: String,
}

/// Request para crear NFT de lote
#[derive(Debug, Deserialize)]
pub struct CreateNftRequest {
    pub lot_id: String,
    pub name: String,
    pub crop_type: String,
    pub farm_location: String,
    pub harvest_date: chrono::DateTime<chrono::Utc>,
    pub quantity: u64,
    pub unit: String,
}

/// Obtener estadísticas del productor
pub async fn get_producer_stats(
    _solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // En un entorno real, esto obtendría datos de la base de datos
    // Por ahora, simulamos datos realistas pero dinámicos
    let stats = ProducerStats {
        total_lots: 15,
        total_nfts: 12,
        active_lots: 8,
        total_rewards: "3.5 SOL".to_string(),
        wallet_balance: "25.8 SOL".to_string(),
    };

    Ok(HttpResponse::Ok().json(stats))
}

/// Crear NFT para lote agrícola
pub async fn create_lot_nft(
    req: web::Json<CreateNftRequest>,
    solana_client: web::Data<SolanaClient>,
    config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // Validar datos de entrada
    if req.lot_id.is_empty() || req.name.is_empty() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "lot_id y name son requeridos"
        })));
    }

    // Preparar datos para el cliente de Solana
    let lot_nft_data = LotNftData {
        lot_id: req.lot_id.clone(),
        producer_wallet: "producer_wallet_placeholder".to_string(), // En producción vendría del JWT
        name: req.name.clone(),
        symbol: "KAIROS".to_string(),
        uri: format!("https://kairos.ag/nft/{}", req.lot_id),
        crop_type: req.crop_type.clone(),
        farm_location: req.farm_location.clone(),
        harvest_date: req.harvest_date,
        quantity: req.quantity,
        unit: req.unit.clone(),
    };

    // Llamar a la función real de creación de NFT
    match solana_client.create_lot_nft(lot_nft_data).await {
        Ok(result) => {
            let cluster = if config.debug_enabled { "devnet" } else { "mainnet" };
            let transaction_url = Some(format!("https://explorer.solana.com/tx/{}?cluster={}", result.transaction_signature, cluster));

            let response = serde_json::json!({
                "success": true,
                "nft": result,
                "message": "NFT creado exitosamente",
                "transaction_url": transaction_url
            });

            Ok(HttpResponse::Created().json(response))
        }
        Err(e) => {
            log::error!("Error creando NFT: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error creando NFT: {}", e)
            })))
        }
    }
}

/// Obtener NFTs del productor
pub async fn get_producer_nfts(
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // En producción, esto filtraría por la wallet del productor autenticado
    match solana_client.get_producer_nfts("producer_wallet_placeholder").await {
        Ok(nfts) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "nfts": nfts
            })))
        }
        Err(e) => {
            log::error!("Error obteniendo NFTs: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error obteniendo NFTs: {}", e)
            })))
        }
    }
}
