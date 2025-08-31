//! Módulo de integración blockchain para Kairos
//!
//! Este módulo maneja la integración con Solana para operaciones comerciales.
//! Solo las transacciones importantes van on-chain, manteniendo la eficiencia.

pub mod client;
pub mod types;
pub mod services;
pub mod config;

// Re-exportar tipos principales
pub use types::*;
pub use client::SolanaClient;
pub use services::BlockchainService;

// Configuración por defecto para desarrollo
pub const DEFAULT_SOLANA_RPC: &str = "https://api.devnet.solana.com";
pub const DEFAULT_PROGRAM_ID: &str = "KaiAgroTrace11111111111111111111111111111111";
