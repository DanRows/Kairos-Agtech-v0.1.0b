//! Servicios de negocio para integración blockchain
//!
//! Esta capa maneja la lógica de negocio relacionada con blockchain,
//! integrándose con los servicios existentes de Kairos.

use diesel::prelude::*;
use diesel::r2d2::{ConnectionManager, PooledConnection};
use uuid::Uuid;
use crate::{
    models::lot::Lot,
    models::db_types::LotStatus,
    schema::lots,
    blockchain::{
        types::*,
        client::SolanaClient,
        config::BlockchainConfig,
    },
};

/// Servicio principal de blockchain para Kairos
pub struct BlockchainService {
    solana_client: SolanaClient,
}

impl BlockchainService {
    /// Crear nuevo servicio blockchain
    pub fn new(config: BlockchainConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let solana_client = SolanaClient::new(config)?;
        Ok(Self { solana_client })
    }

    /// Procesar venta de lote con transacción blockchain
    pub async fn process_lot_sale(
        &self,
        conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
        lot_id: Uuid,
        sale_data: LotSaleTransaction,
    ) -> Result<BlockchainTransaction, Box<dyn std::error::Error>> {
        // Verificar que el lote existe y está disponible
        let lot = lots::table
            .find(lot_id)
            .first::<Lot>(conn)
            .map_err(|_| "Lote no encontrado")?;

        if lot.current_status != LotStatus::ReadyForHarvest && lot.current_status != LotStatus::Harvested {
            return Err("Lote no disponible para venta".into());
        }

        // Crear transacción blockchain
        let tx_response = self.solana_client
            .create_lot_sale_transaction(sale_data.clone())
            .await?;

        // Guardar el status antes de moverlo
        let tx_status = tx_response.status.clone();

        // Crear registro de transacción en base de datos
        let blockchain_tx = BlockchainTransaction {
            id: Uuid::new_v4(),
            transaction_type: TransactionType::LotSale,
            solana_signature: tx_response.signature.clone(),
            lot_id,
            buyer_wallet: Some(sale_data.buyer_wallet),
            seller_wallet: Some(sale_data.seller_wallet),
            amount: Some(sale_data.price),
            currency: Some(sale_data.currency),
            metadata: sale_data.terms,
            status: tx_response.status,
            created_at: chrono::Utc::now(),
        };

        // Aquí iría el código para guardar en tabla blockchain_transactions
        // Por ahora, solo retornamos la transacción

        // Actualizar estado del lote si la transacción fue exitosa
        if tx_status == TransactionStatus::Confirmed {
            diesel::update(lots::table.find(lot_id))
                .set(lots::current_status.eq(LotStatus::Sold))
                .execute(conn)?;
        }

        Ok(blockchain_tx)
    }

    /// Verificar transacción blockchain
    pub async fn verify_transaction(
        &self,
        signature: &str,
    ) -> Result<TransactionStatus, Box<dyn std::error::Error>> {
        self.solana_client.verify_transaction(signature).await
    }

    /// Obtener información de wallet
    pub async fn get_wallet_info(
        &self,
        wallet_address: &str,
    ) -> Result<WalletInfo, Box<dyn std::error::Error>> {
        self.solana_client.get_wallet_info(wallet_address).await
    }

    /// Validar dirección de wallet
    pub fn validate_wallet(&self, wallet_address: &str) -> bool {
        self.solana_client.validate_wallet(wallet_address)
    }

    /// Obtener balance de wallet
    pub async fn get_wallet_balance(
        &self,
        wallet_address: &str,
    ) -> Result<u64, Box<dyn std::error::Error>> {
        self.solana_client.get_balance(wallet_address).await
    }

    /// Obtener estado de la red blockchain
    pub async fn get_network_status(&self) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        self.solana_client.get_network_status().await
    }

    /// Transferir propiedad de un lote usando contratos inteligentes
    pub async fn transfer_ownership(
        &self,
        lot_id: Uuid,
        from_wallet: &str,
        to_wallet: &str,
        metadata: serde_json::Value,
    ) -> Result<BlockchainTransaction, Box<dyn std::error::Error>> {
        // Validar wallets
        if !self.validate_wallet(from_wallet) || !self.validate_wallet(to_wallet) {
            return Err("Dirección de wallet inválida".into());
        }

        // Crear transacción de transferencia (gratuita)
        let transfer_data = LotSaleTransaction {
            lot_id,
            buyer_wallet: to_wallet.to_string(),
            seller_wallet: from_wallet.to_string(),
            price: 0.0, // Transferencia gratuita
            currency: "SOL".to_string(),
            terms: metadata,
        };

        // Procesar como venta gratuita (reutilizar lógica existente)
        // NOTA: En implementación completa, esto llamaría al MarketContract
        let tx_response = self.solana_client
            .create_lot_sale_transaction(transfer_data.clone())
            .await?;

        // Crear registro de transacción
        let blockchain_tx = BlockchainTransaction {
            id: Uuid::new_v4(),
            transaction_type: TransactionType::OwnershipTransfer,
            solana_signature: tx_response.signature.clone(),
            lot_id,
            buyer_wallet: Some(to_wallet.to_string()),
            seller_wallet: Some(from_wallet.to_string()),
            amount: Some(0.0),
            currency: Some("SOL".to_string()),
            metadata: transfer_data.terms,
            status: tx_response.status,
            created_at: chrono::Utc::now(),
        };

        Ok(blockchain_tx)
    }

    /// Verificar QR con datos blockchain
    pub async fn verify_qr_blockchain(
        &self,
        qr_data: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        // Parsear datos del QR (formato esperado: "lot_id:signature:timestamp")
        let parts: Vec<&str> = qr_data.split(':').collect();
        if parts.len() != 3 {
            return Err("Formato de QR inválido".into());
        }

        let _lot_id_str = parts[0];
        let signature = parts[1];

        // Verificar que el lote existe (esto requeriría acceso a BD)
        // Por ahora, solo verificamos la transacción en blockchain
        let tx_status = self.solana_client.verify_transaction(signature).await?;

        // La verificación es exitosa si la transacción está confirmada
        Ok(tx_status == TransactionStatus::Confirmed)
    }

    /// Obtener historial de transacciones
    pub async fn get_transaction_history(
        &self,
        wallet_address: &str,
        limit: Option<usize>,
    ) -> Result<Vec<BlockchainTransaction>, Box<dyn std::error::Error>> {
        // Validar wallet
        if !self.validate_wallet(wallet_address) {
            return Err("Dirección de wallet inválida".into());
        }

        // En implementación completa, esto consultaría la base de datos
        // para obtener todas las transacciones relacionadas con esta wallet
        // Por ahora, retornamos lista vacía
        let transactions = Vec::new();

        // Aplicar límite si se especifica
        let limit = limit.unwrap_or(50);
        let transactions = transactions.into_iter().take(limit).collect();

        Ok(transactions)
    }

    /// Procesar pago con escrow usando contratos inteligentes
    pub async fn process_escrow_payment(
        &self,
        lot_id: Uuid,
        buyer_wallet: &str,
        seller_wallet: &str,
        amount: f64,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // Validar wallets
        if !self.validate_wallet(buyer_wallet) || !self.validate_wallet(seller_wallet) {
            return Err("Dirección de wallet inválida".into());
        }

        // Crear datos de transacción con escrow
        let escrow_data = LotSaleTransaction {
            lot_id,
            buyer_wallet: buyer_wallet.to_string(),
            seller_wallet: seller_wallet.to_string(),
            price: amount,
            currency: "SOL".to_string(),
            terms: serde_json::json!({
                "escrow_enabled": true,
                "payment_type": "escrow",
                "created_at": chrono::Utc::now().timestamp()
            }),
        };

        // Procesar transacción con escrow
        // NOTA: En implementación completa, esto llamaría al MarketContract
        let tx_response = self.solana_client
            .create_lot_sale_transaction(escrow_data)
            .await?;

        Ok(tx_response.signature)
    }

    /// Obtener estado de contratos inteligentes
    pub async fn get_contract_status(&self) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let status = serde_json::json!({
            "trace_contract": {
                "program_id": "Trace11111111111111111111111111111111111",
                "status": "ready",
                "features": ["trace_registration", "trace_verification", "history_tracking"]
            },
            "market_contract": {
                "program_id": "Market111111111111111111111111111111111111",
                "status": "ready",
                "features": ["sale_offers", "escrow_system", "dispute_resolution"]
            },
            "blockchain_network": {
                "rpc_url": "https://api.devnet.solana.com",
                "status": "connected"
            }
        });

        Ok(status)
    }

    /// Registrar trazabilidad usando TraceContract
    pub async fn register_product_trace(
        &self,
        product_id: String,
        producer_wallet: &str,
        _location: String,
        _quality_data: String,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // Validar inputs
        if !self.validate_wallet(producer_wallet) {
            return Err("Wallet del productor inválida".into());
        }

        // En implementación completa, esto llamaría al TraceContract
        // Por ahora, simulamos la transacción
        let mock_signature = format!("trace_{}_sig_{}", product_id, chrono::Utc::now().timestamp());

        Ok(mock_signature)
    }

    /// Verificar trazabilidad usando TraceContract
    pub async fn verify_product_trace(
        &self,
        product_id: String,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // En implementación completa, esto consultaría el TraceContract
        // Por ahora, retornamos datos simulados
        let trace_data = serde_json::json!({
            "product_id": product_id,
            "is_valid": true,
            "producer_verified": true,
            "trace_entries": 3,
            "last_updated": chrono::Utc::now().timestamp(),
            "blockchain_verified": true
        });

        Ok(trace_data)
    }
}
