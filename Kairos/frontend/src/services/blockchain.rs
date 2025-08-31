//! Servicios para integración blockchain en el frontend

use serde::{Deserialize, Serialize};
use crate::services::api::{api_url, fetch_with_auth};

/// Información de wallet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletInfo {
    pub address: String,
    pub balance_lamports: u64,
    pub balance_sol: f64,
    pub is_valid: bool,
}

/// Respuesta de validación de wallet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletValidationResponse {
    pub validation: WalletValidation,
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletValidation {
    pub wallet_address: String,
    pub is_valid: bool,
    pub message: String,
}

/// Respuesta de información de wallet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletInfoResponse {
    pub wallet: WalletInfo,
    pub success: bool,
    pub message: String,
}

/// Respuesta de transacción
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionResponse {
    pub transaction: BlockchainTransaction,
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockchainTransaction {
    pub id: String,
    pub transaction_type: String,
    pub solana_signature: String,
    pub lot_id: String,
    pub buyer_wallet: Option<String>,
    pub seller_wallet: Option<String>,
    pub amount: Option<f64>,
    pub currency: Option<String>,
    pub metadata: serde_json::Value,
    pub status: String,
    pub created_at: String,
}

/// Request para venta de lote
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LotSaleRequest {
    pub lot_id: String,
    pub buyer_wallet: String,
    pub seller_wallet: String,
    pub price: f64,
    pub currency: String,
    pub terms: serde_json::Value,
}

/// Request para transferencia
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferRequest {
    pub lot_id: String,
    pub from_wallet: String,
    pub to_wallet: String,
    pub metadata: serde_json::Value,
}

/// Estado de transacción
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionStatusResponse {
    pub signature: String,
    pub status: String,
    pub success: bool,
    pub message: Option<String>,
}

/// Información de red blockchain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkStatus {
    pub network: serde_json::Value,
    pub success: bool,
    pub available: bool,
}

/// Capacidades blockchain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockchainCapabilities {
    pub blockchain_available: bool,
    pub supported_operations: serde_json::Value,
    pub features: serde_json::Value,
    pub network: Option<String>,
    pub mode: String,
}

/// Servicio blockchain para frontend
pub struct BlockchainService;

impl BlockchainService {
    /// Procesar venta de lote con blockchain
    pub async fn process_lot_sale(
        request: LotSaleRequest,
    ) -> Result<TransactionResponse, String> {
        let url = api_url("/blockchain/lots/sale");

        match fetch_with_auth("POST", &url, Some(serde_json::to_value(request).unwrap())).await {
            Ok(response) => {
                if response.status() == 200 {
                    match response.json::<TransactionResponse>().await {
                        Ok(data) => Ok(data),
                        Err(e) => Err(format!("Error parseando respuesta: {}", e)),
                    }
                } else {
                    Err(format!("Error del servidor: {}", response.status()))
                }
            }
            Err(e) => Err(format!("Error de red: {}", e)),
        }
    }

    /// Transferir propiedad de lote
    pub async fn transfer_lot_ownership(
        request: TransferRequest,
    ) -> Result<TransactionResponse, String> {
        let url = api_url("/blockchain/lots/transfer");

        match fetch_with_auth("POST", &url, Some(serde_json::to_value(request).unwrap())).await {
            Ok(response) => {
                if response.status() == 200 {
                    match response.json::<TransactionResponse>().await {
                        Ok(data) => Ok(data),
                        Err(e) => Err(format!("Error parseando respuesta: {}", e)),
                    }
                } else {
                    Err(format!("Error del servidor: {}", response.status()))
                }
            }
            Err(e) => Err(format!("Error de red: {}", e)),
        }
    }

    /// Verificar estado de transacción
    pub async fn verify_transaction(
        signature: &str,
    ) -> Result<TransactionStatusResponse, String> {
        let url = api_url(&format!("/blockchain/transactions/{}/status", signature));

        match fetch_with_auth("GET", &url, None).await {
            Ok(response) => {
                if response.status() == 200 {
                    match response.json::<TransactionStatusResponse>().await {
                        Ok(data) => Ok(data),
                        Err(e) => Err(format!("Error parseando respuesta: {}", e)),
                    }
                } else {
                    Err(format!("Error del servidor: {}", response.status()))
                }
            }
            Err(e) => Err(format!("Error de red: {}", e)),
        }
    }

    /// Validar dirección de wallet
    pub async fn validate_wallet(
        wallet_address: &str,
    ) -> Result<WalletValidationResponse, String> {
        let url = api_url("/blockchain/wallet/validate");
        let request = serde_json::json!({ "wallet_address": wallet_address });

        match fetch_with_auth("POST", &url, Some(request)).await {
            Ok(response) => {
                if response.status() == 200 {
                    match response.json::<WalletValidationResponse>().await {
                        Ok(data) => Ok(data),
                        Err(e) => Err(format!("Error parseando respuesta: {}", e)),
                    }
                } else {
                    Err(format!("Error del servidor: {}", response.status()))
                }
            }
            Err(e) => Err(format!("Error de red: {}", e)),
        }
    }

    /// Obtener información de wallet
    pub async fn get_wallet_info(
        wallet_address: &str,
    ) -> Result<WalletInfoResponse, String> {
        let url = api_url(&format!("/blockchain/wallet/{}/info", wallet_address));

        match fetch_with_auth("GET", &url, None).await {
            Ok(response) => {
                if response.status() == 200 {
                    match response.json::<WalletInfoResponse>().await {
                        Ok(data) => Ok(data),
                        Err(e) => Err(format!("Error parseando respuesta: {}", e)),
                    }
                } else {
                    Err(format!("Error del servidor: {}", response.status()))
                }
            }
            Err(e) => Err(format!("Error de red: {}", e)),
        }
    }

    /// Obtener balance de wallet
    pub async fn get_wallet_balance(
        wallet_address: &str,
    ) -> Result<f64, String> {
        let url = api_url(&format!("/blockchain/wallet/{}/balance", wallet_address));

        match fetch_with_auth("GET", &url, None).await {
            Ok(response) => {
                if response.status() == 200 {
                    match response.json::<serde_json::Value>().await {
                        Ok(data) => {
                            if let Some(balance) = data.get("balance_sol").and_then(|b| b.as_f64()) {
                                Ok(balance)
                            } else {
                                Err("Balance no encontrado en respuesta".to_string())
                            }
                        }
                        Err(e) => Err(format!("Error parseando respuesta: {}", e)),
                    }
                } else {
                    Err(format!("Error del servidor: {}", response.status()))
                }
            }
            Err(e) => Err(format!("Error de red: {}", e)),
        }
    }

    /// Obtener estado de la red blockchain
    pub async fn get_network_status() -> Result<NetworkStatus, String> {
        let url = api_url("/blockchain/network/status");

        match fetch_with_auth("GET", &url, None).await {
            Ok(response) => {
                if response.status() == 200 {
                    match response.json::<NetworkStatus>().await {
                        Ok(data) => Ok(data),
                        Err(e) => Err(format!("Error parseando respuesta: {}", e)),
                    }
                } else {
                    Err(format!("Error del servidor: {}", response.status()))
                }
            }
            Err(e) => Err(format!("Error de red: {}", e)),
        }
    }

    /// Obtener capacidades blockchain
    pub async fn get_capabilities() -> Result<BlockchainCapabilities, String> {
        let url = api_url("/blockchain/capabilities");

        match fetch_with_auth("GET", &url, None).await {
            Ok(response) => {
                if response.status() == 200 {
                    match response.json::<BlockchainCapabilities>().await {
                        Ok(data) => Ok(data),
                        Err(e) => Err(format!("Error parseando respuesta: {}", e)),
                    }
                } else {
                    Err(format!("Error del servidor: {}", response.status()))
                }
            }
            Err(e) => Err(format!("Error de red: {}", e)),
        }
    }
}
