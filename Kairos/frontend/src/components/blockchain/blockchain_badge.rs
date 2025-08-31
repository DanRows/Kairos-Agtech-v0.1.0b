//! Componente badge para indicar soporte blockchain

use dioxus::prelude::*;
use crate::hooks::use_i18n;
use crate::i18n::translations::get_translation;

/// Tipos de badges blockchain
#[derive(Clone, PartialEq)]
pub enum BlockchainBadgeType {
    Available,
    Required,
    Optional,
    Disabled,
}

/// Componente badge para blockchain
#[component]
pub fn BlockchainBadge(
    badge_type: BlockchainBadgeType,
    #[props(default = false)] compact: bool
) -> Element {
    let lang = use_i18n();

    // Traducciones
    let available_text = get_translation(lang(), "blockchain.badge.available");
    let required_text = get_translation(lang(), "blockchain.badge.required");
    let optional_text = get_translation(lang(), "blockchain.badge.optional");
    let disabled_text = get_translation(lang(), "blockchain.badge.disabled");

    let (text, class, icon) = match badge_type {
        BlockchainBadgeType::Available => (available_text, "badge-blockchain-available", "🔗"),
        BlockchainBadgeType::Required => (required_text, "badge-blockchain-required", "⚠️"),
        BlockchainBadgeType::Optional => (optional_text, "badge-blockchain-optional", "💡"),
        BlockchainBadgeType::Disabled => (disabled_text, "badge-blockchain-disabled", "🚫"),
    };

    if compact {
        rsx! {
            span { class: "badge {class} compact",
                span { class: "badge-icon", "{icon}" }
            }
        }
    } else {
        rsx! {
            span { class: "badge {class}",
                span { class: "badge-icon", "{icon}" }
                span { class: "badge-text", "{text}" }
            }
        }
    }
}

/// Componente para mostrar capacidades blockchain
#[component]
pub fn BlockchainCapabilities() -> Element {
    let lang = use_i18n();

    let capabilities_title = get_translation(lang(), "blockchain.capabilities.title");
    let lot_sales_text = get_translation(lang(), "blockchain.capabilities.lot_sales");
    let transfers_text = get_translation(lang(), "blockchain.capabilities.transfers");
    let verification_text = get_translation(lang(), "blockchain.capabilities.verification");
    let wallet_text = get_translation(lang(), "blockchain.capabilities.wallet");

    rsx! {
        div { class: "blockchain-capabilities",
            h4 { class: "capabilities-title", "{capabilities_title}" }
            div { class: "capabilities-grid",
                div { class: "capability-item",
                    BlockchainBadge { badge_type: BlockchainBadgeType::Available }
                    span { class: "capability-text", "{lot_sales_text}" }
                }
                div { class: "capability-item",
                    BlockchainBadge { badge_type: BlockchainBadgeType::Available }
                    span { class: "capability-text", "{transfers_text}" }
                }
                div { class: "capability-item",
                    BlockchainBadge { badge_type: BlockchainBadgeType::Available }
                    span { class: "capability-text", "{verification_text}" }
                }
                div { class: "capability-item",
                    BlockchainBadge { badge_type: BlockchainBadgeType::Required }
                    span { class: "capability-text", "{wallet_text}" }
                }
            }
        }
    }
}

/// Hook para verificar si blockchain está disponible
pub fn use_blockchain_available() -> Signal<bool> {
    use_signal(|| true) // En desarrollo, asumimos que está disponible
}

/// Hook para obtener estado de red blockchain
pub fn use_blockchain_network() -> Signal<String> {
    use_signal(|| "Solana Devnet".to_string())
}
