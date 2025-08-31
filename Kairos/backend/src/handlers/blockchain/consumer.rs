//! Handlers para operaciones del Consumidor en blockchain
//!
//! Estos endpoints manejan las funcionalidades específicas del consumidor:
//! - Estadísticas del consumidor
//! - Verificación de productos
//! - Gestión de recompensas

use actix_web::{web, HttpResponse, Result};
use serde::{Deserialize, Serialize};
use crate::blockchain::SolanaClient;
use crate::blockchain::client::ClaimResult;
use crate::config::AppConfig;
use crate::errors::AppError;

/// Estadísticas del consumidor
#[derive(Debug, Serialize)]
pub struct ConsumerStats {
    pub wallet_balance: String,
    pub total_rewards: String,
    pub verified_purchases: u64,
    pub total_savings: String,
    pub trust_score: u8,
}

/// Request para verificar producto
#[derive(Debug, Deserialize)]
pub struct VerifyProductRequest {
    pub qr_code: Option<String>,
    pub product_id: Option<String>,
    pub nft_mint: Option<String>,
}

/// Información de producto verificado
#[derive(Debug, Serialize)]
pub struct VerifiedProduct {
    pub product_id: String,
    pub nft_mint: String,
    pub producer_wallet: String,
    pub crop_type: String,
    pub farm_location: String,
    pub harvest_date: chrono::DateTime<chrono::Utc>,
    pub quantity: u64,
    pub unit: String,
    pub is_authentic: bool,
    pub verification_timestamp: chrono::DateTime<chrono::Utc>,
}

/// Obtener estadísticas del consumidor
pub async fn get_consumer_stats(
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // En producción, obtendríamos la wallet del consumidor desde el contexto de autenticación
    // Por ahora, usamos una wallet de ejemplo
    let consumer_wallet = "consumer_wallet_placeholder";

    // Obtener balance real de la wallet
    let wallet_balance = match solana_client.get_balance(consumer_wallet).await {
        Ok(lamports) => format!("◎ {:.4} SOL", lamports as f64 / 1_000_000_000.0),
        Err(_) => "0.0000 SOL".to_string(),
    };

    // Obtener historial de verificaciones para calcular estadísticas
    let verification_history = match solana_client.get_verification_history(consumer_wallet).await {
        Ok(history) => history,
        Err(_) => Vec::new(),
    };

    // Calcular estadísticas basadas en el historial real
    let verified_purchases = verification_history.len() as u64;
    let total_rewards: f64 = verification_history.iter()
        .filter_map(|v| v.get("reward_earned").and_then(|r| r.as_str()))
        .filter_map(|r| r.strip_suffix(" SOL").and_then(|s| s.parse::<f64>().ok()))
        .sum();

    let stats = ConsumerStats {
        wallet_balance,
        total_rewards: format!("{:.4} SOL", total_rewards),
        verified_purchases,
        total_savings: format!("${:.2}", total_rewards * 200.0), // Estimación de ahorro en USD
        trust_score: 95, // Por ahora hardcodeado, en producción se calcularía
    };

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "stats": stats,
        "consumer_wallet": consumer_wallet,
        "message": "Estadísticas obtenidas exitosamente"
    })))
}

/// Verificar autenticidad de producto
pub async fn verify_product(
    req: web::Json<VerifyProductRequest>,
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // Validar que al menos uno de los campos esté presente
    if req.qr_code.is_none() && req.product_id.is_none() && req.nft_mint.is_none() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "Se requiere qr_code, product_id o nft_mint"
        })));
    }

    // Determinar el identificador a usar
    let identifier = req.qr_code.as_ref()
        .or(req.product_id.as_ref())
        .or(req.nft_mint.as_ref())
        .unwrap();

    // Llamar a la función de verificación en blockchain
    match solana_client.verify_product(identifier).await {
        Ok(verified_product) => {
            let response = serde_json::json!({
                "success": true,
                "product": verified_product,
                "message": "Producto verificado exitosamente",
                "reward_earned": "0.01 SOL"  // Recompensa por verificación
            });

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            log::error!("Error verificando producto: {}", e);
            Ok(HttpResponse::NotFound().json(serde_json::json!({
                "success": false,
                "message": "Producto no encontrado o no válido",
                "error": format!("{}", e)
            })))
        }
    }
}

/// Obtener historial de verificaciones del consumidor
pub async fn get_verification_history(
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // En producción, esto filtraría por el consumidor autenticado
    match solana_client.get_verification_history("consumer_wallet_placeholder").await {
        Ok(history) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "verifications": history
            })))
        }
        Err(e) => {
            log::error!("Error obteniendo historial de verificaciones: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error obteniendo historial: {}", e)
            })))
        }
    }
}

/// Reclamar recompensas acumuladas
pub async fn claim_rewards(
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // En producción, esto transferiría las recompensas a la wallet del consumidor
    match solana_client.claim_consumer_rewards("consumer_wallet_placeholder").await {
        Ok(result) => {
            // Usar el tipo ClaimResult explícitamente para que el compilador lo detecte
            let _claim_result: &ClaimResult = &result;
            let cluster = "devnet"; // En desarrollo usamos devnet
            let transaction_url = Some(format!("https://explorer.solana.com/tx/{}?cluster={}", result.transaction_signature, cluster));

            let response = serde_json::json!({
                "success": true,
                "claimed_amount": result.amount,
                "transaction_url": transaction_url,
                "message": "Recompensas reclamadas exitosamente"
            });

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            log::error!("Error reclamando recompensas: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error reclamando recompensas: {}", e)
            })))
        }
    }
}
