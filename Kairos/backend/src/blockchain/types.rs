//! Tipos de datos para integración blockchain

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Representa una transacción comercial en blockchain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockchainTransaction {
    pub id: Uuid,
    pub transaction_type: TransactionType,
    pub solana_signature: String,
    pub lot_id: Uuid,
    pub buyer_wallet: Option<String>,
    pub seller_wallet: Option<String>,
    pub amount: Option<f64>,
    pub currency: Option<String>,
    pub metadata: serde_json::Value,
    pub status: TransactionStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Tipos de transacciones comerciales soportadas
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransactionType {
    /// Venta de un lote agrícola
    LotSale,
    /// Transferencia de propiedad
    OwnershipTransfer,
    /// Certificación de calidad
    QualityCertification,
    /// Contrato de suministro
    SupplyContract,
    /// Pago automático
    AutomatedPayment,
}

/// Estados de transacción
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TransactionStatus {
    Pending,
    Confirmed,
    Failed,
    Expired,
}

/// Datos para crear una transacción de venta de lote
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LotSaleTransaction {
    pub lot_id: Uuid,
    pub buyer_wallet: String,
    pub seller_wallet: String,
    pub price: f64,
    pub currency: String,
    pub terms: serde_json::Value,
}

/// Respuesta de transacción blockchain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionResponse {
    pub signature: String,
    pub status: TransactionStatus,
    pub confirmation_time: Option<chrono::DateTime<chrono::Utc>>,
    pub fee: u64,
    pub error: Option<String>,
}

/// Información de wallet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletInfo {
    pub address: String,
    pub balance: u64, // en lamports
    pub is_valid: bool,
}

/// Información de conexión de wallet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletConnection {
    pub wallet_address: String,
    pub is_connected: bool,
    pub balance: u64, // en lamports
    pub last_connected: chrono::DateTime<chrono::Utc>,
    pub connection_type: String,
}

/// Datos de transacción para firma
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionData {
    pub from_wallet: String,
    pub to_wallet: String,
    pub amount: u64, // en lamports
    pub data_size: usize,
    pub memo: Option<String>,
}

/// Transacción preparada para firma
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreparedTransaction {
    pub transaction_data: TransactionData,
    pub estimated_fee: u64, // en lamports
    pub expiration_time: chrono::DateTime<chrono::Utc>,
    pub network_fee: f64, // en SOL
    pub prepared_at: chrono::DateTime<chrono::Utc>,
}

/// Transacción de wallet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletTransaction {
    pub signature: String,
    pub from_address: Option<String>,
    pub to_address: Option<String>,
    pub amount: Option<u64>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub status: TransactionStatus,
    pub transaction_type: String,
}

/// Información de contrato inteligente
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractInfo {
    pub program_id: String,
    pub name: String,
    pub version: String,
    pub status: String,
    pub features: Vec<String>,
    pub deployed_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Estado de escrow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EscrowStatus {
    Pending,
    Funded,
    Released,
    Disputed,
    Cancelled,
}

/// Información de escrow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowInfo {
    pub escrow_id: String,
    pub lot_id: Uuid,
    pub buyer_wallet: String,
    pub seller_wallet: String,
    pub amount: u64, // en lamports
    pub status: EscrowStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub funded_at: Option<chrono::DateTime<chrono::Utc>>,
    pub released_at: Option<chrono::DateTime<chrono::Utc>>,
    pub dispute_reason: Option<String>,
}

/// Datos de trazabilidad de producto
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductTrace {
    pub product_id: String,
    pub producer_wallet: String,
    pub current_location: String,
    pub quality_data: serde_json::Value,
    pub trace_entries: Vec<TraceEntry>,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_updated: chrono::DateTime<chrono::Utc>,
}

/// Entrada de trazabilidad
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceEntry {
    pub location: String,
    pub quality_data: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub recorded_by: String, // wallet address
    pub notes: Option<String>,
}

/// Datos para crear NFT de lote agrícola
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LotNftData {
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

/// Resultado de creación de NFT
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NftCreationResult {
    pub lot_id: String,
    pub nft_mint: String,
    pub metadata_account: String,
    pub transaction_signature: String,
    pub trace_account: String,
    pub status: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Datos de evento agrícola para logging en blockchain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgriculturalEventData {
    pub lot_id: String,
    pub producer_wallet: String,
    pub event_type: String,
    pub description: String,
    pub location: String,
    pub metadata: serde_json::Value,
}

/// Resultado de logging de evento agrícola
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventLoggingResult {
    pub event_id: String,
    pub trace_account: String,
    pub transaction_signature: String,
    pub logged_at: chrono::DateTime<chrono::Utc>,
    pub status: String,
}

/// Resultado de verificación de trazabilidad
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceVerificationResult {
    pub lot_id: String,
    pub exists: bool,
    pub is_valid: bool,
    pub producer_wallet: String,
    pub trace_account: String,
    pub nft_mint: Option<String>,
    pub event_count: u32,
    pub last_verified: chrono::DateTime<chrono::Utc>,
}

/// Estado interno de cuenta de trazabilidad
#[derive(Debug, Clone)]
pub struct TraceAccountStatus {
    pub exists: bool,
    pub trace_account: String,
    pub nft_mint: Option<String>,
    pub event_count: u32,
}

/// Información de NFT de lote
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LotNftInfo {
    pub lot_id: String,
    pub nft_mint: String,
    pub metadata_account: String,
    pub trace_account: String,
    pub producer_wallet: String,
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub crop_type: String,
    pub quantity: u64,
    pub unit: String,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub event_count: u32,
}