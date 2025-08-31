//! Componente para mostrar estado de transacciones blockchain

use dioxus::prelude::*;
use crate::hooks::use_i18n;
use crate::i18n::translations::get_translation;
use chrono::Timelike;

/// Estados de transacción
#[derive(Clone, PartialEq, Debug)]
pub enum TransactionState {
    Pending,
    Processing,
    Confirmed,
    Failed,
}

/// Información de transacción
#[derive(Clone, PartialEq)]
pub struct TransactionInfo {
    pub id: String,
    pub status: TransactionState,
    pub signature: Option<String>,
    pub description: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Componente para mostrar estado de transacción
#[component]
pub fn TransactionStatus(
    transaction: TransactionInfo,
    #[props(default = false)] compact: bool
) -> Element {
    let lang = use_i18n();

    // Traducciones
    let pending_text = get_translation(lang(), "blockchain.status.pending");
    let processing_text = get_translation(lang(), "blockchain.status.processing");
    let confirmed_text = get_translation(lang(), "blockchain.status.confirmed");
    let failed_text = get_translation(lang(), "blockchain.status.failed");
    let view_explorer_text = get_translation(lang(), "blockchain.view_explorer");

    let (status_text, status_class, icon) = match transaction.status {
        TransactionState::Pending => (pending_text, "status-pending", "⏳"),
        TransactionState::Processing => (processing_text, "status-processing", "⚙️"),
        TransactionState::Confirmed => (confirmed_text, "status-confirmed", "✅"),
        TransactionState::Failed => (failed_text, "status-failed", "❌"),
    };

    let signature_clone = transaction.signature.clone();
    let view_on_explorer = move |_| {
        if let Some(sig) = &signature_clone {
            let explorer_url = format!("https://explorer.solana.com/tx/{}?cluster=devnet", sig);
            if let Some(window) = web_sys::window() {
                let _ = window.open_with_url(&explorer_url);
            }
        }
    };

    if compact {
        rsx! {
            div { class: "transaction-status-compact {status_class}",
                span { class: "status-icon", "{icon}" }
                span { class: "status-text", "{status_text}" }
                if let Some(_) = &transaction.signature {
                    button {
                        class: "btn-link",
                        onclick: view_on_explorer,
                        "{view_explorer_text}"
                    }
                }
            }
        }
    } else {
        rsx! {
            div { class: "transaction-status-card",
                div { class: "transaction-header",
                    div { class: "status-indicator {status_class}",
                        span { class: "status-icon", "{icon}" }
                        span { class: "status-text", "{status_text}" }
                    }
                    div { class: "transaction-time",
                        {format!("{}:{}:{}", transaction.timestamp.hour(), transaction.timestamp.minute(), transaction.timestamp.second())}
                    }
                }
                div { class: "transaction-description",
                    "{transaction.description}"
                }
                if let Some(signature) = &transaction.signature {
                    div { class: "transaction-signature",
                        div { class: "signature-label", "Signature:" }
                        div { class: "signature-value",
                            "{&signature[..8]}...{&signature[signature.len()-8..]}"
                        }
                        button {
                            class: "btn btn-ghost btn-sm",
                            onclick: view_on_explorer,
                            "{view_explorer_text}"
                        }
                    }
                }
            }
        }
    }
}

/// Componente para lista de transacciones recientes
#[component]
pub fn TransactionHistory(
    transactions: Vec<TransactionInfo>,
    #[props(default = 5)] max_items: usize
) -> Element {
    let lang = use_i18n();
    let recent_transactions_text = get_translation(lang(), "blockchain.recent_transactions");
    let no_transactions_text = get_translation(lang(), "blockchain.no_transactions");

    let display_transactions = transactions
        .into_iter()
        .take(max_items)
        .collect::<Vec<_>>();

    rsx! {
        div { class: "transaction-history",
            h3 { class: "section-title", "{recent_transactions_text}" }
            if display_transactions.is_empty() {
                div { class: "no-transactions",
                    "{no_transactions_text}"
                }
            } else {
                div { class: "transaction-list",
                    for transaction in display_transactions {
                        TransactionStatus {
                            transaction: transaction,
                            compact: true
                        }
                    }
                }
            }
        }
    }
}
