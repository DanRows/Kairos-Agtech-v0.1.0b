//! Configuración para integración blockchain

use serde::{Deserialize, Serialize};

/// Configuración completa para integración Solana
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockchainConfig {
    /// URL del RPC de Solana
    pub rpc_url: String,
    /// ID del programa smart contract
    pub program_id: String,
    /// Keypair del fee payer (para pagar fees)
    pub fee_payer_keypair: String,
    /// Confirmaciones mínimas requeridas
    pub min_confirmations: usize,
    /// Timeout para transacciones (segundos)
    pub transaction_timeout: u64,
    /// Comisión máxima por transacción (lamports)
    pub max_fee: u64,
    /// Habilitar modo desarrollo
    pub dev_mode: bool,
}

impl Default for BlockchainConfig {
    fn default() -> Self {
        Self {
            rpc_url: "https://api.devnet.solana.com".to_string(),
            program_id: "KaiAgroTrace11111111111111111111111111111111".to_string(),
            fee_payer_keypair: String::new(), // Debe configurarse
            min_confirmations: 1,
            transaction_timeout: 60,
            max_fee: 10_000_000, // 0.01 SOL
            dev_mode: true,
        }
    }
}

impl BlockchainConfig {
    /// Crear configuración desde variables de entorno
    pub fn from_env() -> Self {
        Self {
            rpc_url: std::env::var("SOLANA_RPC_URL")
                .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string()),
            program_id: std::env::var("SOLANA_PROGRAM_ID")
                .unwrap_or_else(|_| "KaiAgroTrace11111111111111111111111111111111".to_string()),
            fee_payer_keypair: std::env::var("SOLANA_FEE_PAYER_KEYPAIR")
                .unwrap_or_default(),
            min_confirmations: std::env::var("SOLANA_MIN_CONFIRMATIONS")
                .unwrap_or_else(|_| "1".to_string())
                .parse()
                .unwrap_or(1),
            transaction_timeout: std::env::var("SOLANA_TRANSACTION_TIMEOUT")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .unwrap_or(60),
            max_fee: std::env::var("SOLANA_MAX_FEE")
                .unwrap_or_else(|_| "10000000".to_string())
                .parse()
                .unwrap_or(10_000_000),
            dev_mode: std::env::var("SOLANA_DEV_MODE")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
        }
    }

    /// Validar configuración
    pub fn validate(&self) -> Result<(), String> {
        if self.rpc_url.is_empty() {
            return Err("RPC URL no puede estar vacío".to_string());
        }

        if self.program_id.len() != 44 {
            return Err("Program ID debe tener 44 caracteres (base58)".to_string());
        }

        if self.fee_payer_keypair.is_empty() && !self.dev_mode {
            return Err("Fee payer keypair requerido en producción".to_string());
        }

        Ok(())
    }
}
