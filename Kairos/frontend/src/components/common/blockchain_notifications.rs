//! Sistema de notificaciones para eventos blockchain
//!
//! Este componente maneja notificaciones automáticas para:
//! - Transacciones completadas
//! - Nuevos NFTs creados
//! - Cambios en balances
//! - Actualizaciones de envíos
//! - Recompensas ganadas

use dioxus::prelude::*;
use crate::components::common::{use_toaster, ToastKind};

/// Tipos de eventos blockchain que generan notificaciones
#[derive(Clone, PartialEq, Debug)]
pub enum BlockchainEvent {
    TransactionCompleted {
        signature: String,
        amount: f64,
        transaction_type: String,
    },
    NftCreated {
        nft_id: String,
        name: String,
    },
    BalanceChanged {
        old_balance: f64,
        new_balance: f64,
        change_type: BalanceChangeType,
    },
    ShipmentUpdated {
        shipment_id: String,
        status: String,
    },
    RewardEarned {
        amount: f64,
        reason: String,
    },
    ConnectionLost,
    ConnectionRestored,
}

#[derive(Clone, PartialEq, Debug)]
pub enum BalanceChangeType {
    Increased,
    Decreased,
}

/// Hook personalizado para manejar notificaciones blockchain
pub fn use_blockchain_notifications() -> BlockchainNotificationHandle {
    let toaster = use_toaster();

    BlockchainNotificationHandle {
        notify: Callback::new(move |event: BlockchainEvent| {
            let message = format_event_message(&event);
            let kind = get_event_kind(&event);

            toaster.push.call(crate::components::common::toaster::Toast {
                kind,
                message,
            });
        }),
    }
}

/// Handle para enviar notificaciones blockchain
#[derive(Clone)]
pub struct BlockchainNotificationHandle {
    pub notify: Callback<BlockchainEvent>,
}

/// Componente principal del sistema de notificaciones blockchain
#[component]
pub fn BlockchainNotificationSystem(children: Element) -> Element {
    let notification_handle = use_blockchain_notifications();
    let last_balance = use_signal(|| None::<f64>);
    let last_transaction_count = use_signal(|| 0);

    // Efecto para monitorear cambios en wallet y transacciones
    use_effect(move || {
        let notification_handle = notification_handle.clone();
        let mut last_balance = last_balance.clone();
        let mut last_transaction_count = last_transaction_count.clone();

        wasm_bindgen_futures::spawn_local(async move {
            loop {
                // Verificar estado de conexión cada 10 segundos
                gloo_timers::future::TimeoutFuture::new(10_000).await;

                // Aquí iría la lógica para verificar cambios en:
                // - Balance de wallet
                // - Nuevas transacciones
                // - Estado de envíos
                // - Nuevos NFTs

                // Ejemplo de monitoreo de balance (simulado)
                if let Ok(Some(current_balance)) = get_current_wallet_balance().await {
                    if let Some(prev_balance) = last_balance() {
                        if (current_balance - prev_balance).abs() > 0.0001 {
                            let change_type = if current_balance > prev_balance {
                                BalanceChangeType::Increased
                            } else {
                                BalanceChangeType::Decreased
                            };

                            notification_handle.notify.call(BlockchainEvent::BalanceChanged {
                                old_balance: prev_balance,
                                new_balance: current_balance,
                                change_type,
                            });
                        }
                    }
                    last_balance.set(Some(current_balance));
                }

                // Verificar nuevas transacciones (simulado)
                if let Ok(transaction_count) = get_transaction_count().await {
                    if transaction_count > last_transaction_count() {
                        // Notificar sobre transacción completada
                        notification_handle.notify.call(BlockchainEvent::TransactionCompleted {
                            signature: format!("txn_{}", transaction_count),
                            amount: 0.01, // Monto simulado
                            transaction_type: "NFT Verification".to_string(),
                        });
                        last_transaction_count.set(transaction_count);
                    }
                }
            }
        });
    });

    rsx! {
        {children}
    }
}

/// Formatear mensaje de evento blockchain
fn format_event_message(event: &BlockchainEvent) -> String {
    match event {
        BlockchainEvent::TransactionCompleted { signature, amount, transaction_type } => {
            let short_signature = if signature.len() >= 8 {
                &signature[..8]
            } else {
                signature
            };
            format!("✅ {} completada: {} ◎ ({})", transaction_type, amount, short_signature)
        }
        BlockchainEvent::NftCreated { nft_id, name } => {
            let short_nft_id = if nft_id.len() >= 8 {
                &nft_id[..8]
            } else {
                nft_id
            };
            format!("🎨 NFT creado: {} ({})", name, short_nft_id)
        }
        BlockchainEvent::BalanceChanged { old_balance, new_balance, change_type } => {
            let change = new_balance - old_balance;
            let symbol = if matches!(change_type, BalanceChangeType::Increased) { "+" } else { "" };
            format!("💰 Balance actualizado: {}◎ {} ({:.4}◎)", symbol, change.abs(), *new_balance)
        }
        BlockchainEvent::ShipmentUpdated { shipment_id, status } => {
            let short_shipment_id = if shipment_id.len() >= 8 {
                &shipment_id[..8]
            } else {
                shipment_id
            };
            format!("🚚 Envío {} actualizado: {}", short_shipment_id, status)
        }
        BlockchainEvent::RewardEarned { amount, reason } => {
            format!("🎁 Recompensa ganada: {} ◎ por {}", amount, reason)
        }
        BlockchainEvent::ConnectionLost => {
            "🔴 Conexión blockchain perdida".to_string()
        }
        BlockchainEvent::ConnectionRestored => {
            "🟢 Conexión blockchain restaurada".to_string()
        }
    }
}

/// Obtener el tipo de toast apropiado para cada evento
fn get_event_kind(event: &BlockchainEvent) -> ToastKind {
    match event {
        BlockchainEvent::TransactionCompleted { .. } => ToastKind::Success,
        BlockchainEvent::NftCreated { .. } => ToastKind::Success,
        BlockchainEvent::BalanceChanged { change_type, .. } => {
            match change_type {
                BalanceChangeType::Increased => ToastKind::Success,
                BalanceChangeType::Decreased => ToastKind::Info,
            }
        }
        BlockchainEvent::ShipmentUpdated { .. } => ToastKind::Info,
        BlockchainEvent::RewardEarned { .. } => ToastKind::Success,
        BlockchainEvent::ConnectionLost => ToastKind::Error,
        BlockchainEvent::ConnectionRestored => ToastKind::Success,
    }
}

/// Funciones auxiliares para obtener datos del sistema (simuladas)
async fn get_current_wallet_balance() -> Result<Option<f64>, String> {
    // En producción, esto obtendría el balance real desde el backend
    // Por ahora, simulamos un balance
    Ok(Some(1.2345))
}

async fn get_transaction_count() -> Result<usize, String> {
    // En producción, esto contaría las transacciones reales
    // Por ahora, simulamos un contador
    Ok(5)
}

/// Función utilitaria para notificar eventos desde cualquier parte de la aplicación
pub fn notify_blockchain_event(event: BlockchainEvent) {
    // Esta función puede ser llamada desde cualquier parte para enviar notificaciones
    // En una implementación completa, usaría un sistema de eventos globales
    log::info!("Blockchain event: {:?}", event);
}
