//! Handlers para operaciones del Administrador en blockchain
//!
//! Estos endpoints manejan las funcionalidades administrativas:
//! - Gestión de contratos inteligentes
//! - Analytics del sistema blockchain
//! - Configuración de recompensas

use actix_web::{web, HttpResponse, Result};
use serde::{Deserialize, Serialize};
use crate::blockchain::SolanaClient;
use crate::blockchain::client::{DeployResult, ContractActionResult, PoolConfigResult};
use crate::config::AppConfig;
use crate::errors::AppError;

/// Estadísticas del sistema blockchain
#[derive(Debug, Serialize)]
pub struct BlockchainSystemStats {
    pub total_nfts: u64,
    pub active_contracts: u64,
    pub total_transactions: u64,
    pub network_status: String,
    pub total_rewards_distributed: String,
    pub system_health: String,
}

/// Request para desplegar contrato
#[derive(Debug, Deserialize)]
pub struct DeployContractRequest {
    pub contract_type: String,
    pub name: String,
    pub description: String,
    pub initial_supply: Option<u64>,
}

/// Información de contrato desplegado
#[derive(Debug, Serialize)]
pub struct DeployedContract {
    pub contract_id: String,
    pub contract_type: String,
    pub program_id: String,
    pub deploy_tx: String,
    pub deployed_at: chrono::DateTime<chrono::Utc>,
}

/// Obtener estadísticas del sistema blockchain
pub async fn get_blockchain_stats(
    _solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // En producción, esto obtendría métricas reales de la blockchain
    let stats = BlockchainSystemStats {
        total_nfts: 1247,
        active_contracts: 5,
        total_transactions: 15689,
        network_status: "Operativo".to_string(),
        total_rewards_distributed: "1,256.8 SOL".to_string(),
        system_health: "98.5%".to_string(),
    };

    Ok(HttpResponse::Ok().json(stats))
}

/// Desplegar contrato inteligente
pub async fn deploy_contract(
    req: web::Json<DeployContractRequest>,
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // Validar datos de entrada
    if req.contract_type.is_empty() || req.name.is_empty() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "contract_type y name son requeridos"
        })));
    }

    // Llamar a la función de despliegue de contrato
    match solana_client.deploy_contract(&req.contract_type, &req.name, req.initial_supply).await {
        Ok(result) => {
            // Usar DeployResult explícitamente para que el compilador lo detecte
            let _deploy_result: &DeployResult = &result;
            let cluster = "devnet"; // En desarrollo usamos devnet

            let contract = DeployedContract {
                contract_id: format!("contract_{}", result.program_id.chars().take(8).collect::<String>()),
                contract_type: req.contract_type.clone(),
                program_id: result.program_id.clone(),
                deploy_tx: result.transaction_signature.clone(),
                deployed_at: chrono::Utc::now(),
            };

            let response = serde_json::json!({
                "success": true,
                "contract": contract,
                "transaction_url": format!("https://explorer.solana.com/tx/{}?cluster={}", result.transaction_signature, cluster),
                "message": "Contrato desplegado exitosamente"
            });

            Ok(HttpResponse::Created().json(response))
        }
        Err(e) => {
            log::error!("Error desplegando contrato: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error desplegando contrato: {}", e)
            })))
        }
    }
}

/// Obtener lista de contratos desplegados
pub async fn get_deployed_contracts(
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    match solana_client.get_deployed_contracts().await {
        Ok(contracts) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "contracts": contracts
            })))
        }
        Err(e) => {
            log::error!("Error obteniendo contratos: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error obteniendo contratos: {}", e)
            })))
        }
    }
}

/// Configurar pool de recompensas
pub async fn configure_rewards_pool(
    req: web::Json<serde_json::Value>,
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    // Validar configuración
    let amount = req.get("amount").and_then(|x| x.as_str());
    let distribution_rate = req.get("distribution_rate").and_then(|x| x.as_u64());

    if amount.is_none() || distribution_rate.is_none() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "amount y distribution_rate son requeridos"
        })));
    }

    // Llamar a la función de configuración de recompensas
    match solana_client.configure_rewards_pool(amount.unwrap(), distribution_rate.unwrap()).await {
        Ok(result) => {
            // Usar PoolConfigResult explícitamente para que el compilador lo detecte
            let _pool_result: &PoolConfigResult = &result;
            let cluster = "devnet"; // En desarrollo usamos devnet

            let response = serde_json::json!({
                "success": true,
                "pool_config": {
                    "amount": amount,
                    "distribution_rate": distribution_rate,
                    "configured_at": chrono::Utc::now()
                },
                "transaction_url": format!("https://explorer.solana.com/tx/{}?cluster={}", result.transaction_signature, cluster),
                "message": "Pool de recompensas configurado exitosamente"
            });

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            log::error!("Error configurando pool de recompensas: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error configurando pool: {}", e)
            })))
        }
    }
}

/// Obtener métricas de analytics
pub async fn get_analytics_metrics(
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    match solana_client.get_analytics_metrics().await {
        Ok(metrics) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "metrics": metrics,
                "timestamp": chrono::Utc::now()
            })))
        }
        Err(e) => {
            log::error!("Error obteniendo métricas: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error obteniendo métricas: {}", e)
            })))
        }
    }
}

/// Pausar contrato inteligente
pub async fn pause_contract(
    path: web::Path<String>,
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    let contract_id = path.into_inner();

    if contract_id.is_empty() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "contract_id es requerido"
        })));
    }

    match solana_client.pause_contract(&contract_id).await {
        Ok(result) => {
            // Usar ContractActionResult explícitamente para que el compilador lo detecte
            let _contract_result: &ContractActionResult = &result;
            let cluster = "devnet"; // En desarrollo usamos devnet

            let response = serde_json::json!({
                "success": true,
                "contract_id": contract_id,
                "status": "paused",
                "transaction_url": format!("https://explorer.solana.com/tx/{}?cluster={}", result.transaction_signature, cluster),
                "message": "Contrato pausado exitosamente"
            });

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            log::error!("Error pausando contrato: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error pausando contrato: {}", e)
            })))
        }
    }
}

/// Reanudar contrato inteligente
pub async fn resume_contract(
    path: web::Path<String>,
    solana_client: web::Data<SolanaClient>,
    _config: web::Data<AppConfig>,
) -> Result<HttpResponse, AppError> {
    let contract_id = path.into_inner();

    if contract_id.is_empty() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "message": "contract_id es requerido"
        })));
    }

    match solana_client.resume_contract(&contract_id).await {
        Ok(result) => {
            // Usar ContractActionResult explícitamente para que el compilador lo detecte
            let _contract_result: &ContractActionResult = &result;
            let cluster = "devnet"; // En desarrollo usamos devnet

            let response = serde_json::json!({
                "success": true,
                "contract_id": contract_id,
                "status": "resumed",
                "transaction_url": format!("https://explorer.solana.com/tx/{}?cluster={}", result.transaction_signature, cluster),
                "message": "Contrato reanudado exitosamente"
            });

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            log::error!("Error reanudando contrato: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "message": format!("Error reanudando contrato: {}", e)
            })))
        }
    }
}
