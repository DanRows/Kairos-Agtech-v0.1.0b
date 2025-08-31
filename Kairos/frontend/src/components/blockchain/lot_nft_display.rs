//! Componente para mostrar NFTs de lotes agrícolas
//!
//! Permite visualizar NFTs de trazabilidad y verificar autenticidad

use dioxus::prelude::*;
use crate::hooks::use_i18n;
use crate::i18n::translations::get_translation;
use crate::components::common::{Button, Spinner};

/// Información de un NFT de lote
#[derive(Clone, PartialEq)]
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
    pub created_at: String,
    pub event_count: u32,
    pub blockchain_url: Option<String>,
}

/// Estado de carga del NFT
#[derive(Clone, PartialEq)]
pub enum NftLoadState {
    Loading,
    Loaded(LotNftInfo),
    Error(String),
}

/// Componente para mostrar un NFT de lote
#[component]
pub fn LotNftCard(nft_info: LotNftInfo) -> Element {
    let lang = use_i18n();

    // Traducciones
    let view_details_text = get_translation(lang(), "blockchain.nft.view_details");
    let verify_authenticity_text = get_translation(lang(), "blockchain.nft.verify_authenticity");
    let blockchain_explorer_text = get_translation(lang(), "blockchain.nft.blockchain_explorer");
    let events_count_text = get_translation(lang(), "blockchain.nft.events_count");
    let created_at_text = get_translation(lang(), "blockchain.nft.created_at");
    let producer_text = get_translation(lang(), "blockchain.nft.producer");

    rsx! {
        div { class: "lot-nft-card",
            // Header
            div { class: "nft-header",
                div { class: "nft-icon", "🌾" }
                h3 { class: "nft-title", "{nft_info.name}" }
                span { class: "nft-symbol", "{nft_info.symbol}" }
            }

            div { class: "nft-content",
                // Información básica del lote
                div { class: "nft-details",
                    div { class: "detail-row",
                        span { class: "label", "Lote ID:" }
                        span { class: "value", "{nft_info.lot_id}" }
                    }
                    div { class: "detail-row",
                        span { class: "label", "Tipo de Cultivo:" }
                        span { class: "value", "{nft_info.crop_type}" }
                    }
                    div { class: "detail-row",
                        span { class: "label", "Cantidad:" }
                        span { class: "value", "{nft_info.quantity} {nft_info.unit}" }
                    }
                    div { class: "detail-row",
                        span { class: "label", "{producer_text}:" }
                        span { class: "value wallet-address",
                            title: "{nft_info.producer_wallet}",
                            "👛 {&nft_info.producer_wallet[..8]}...{&nft_info.producer_wallet[nft_info.producer_wallet.len()-4..]}"
                        }
                    }
                    div { class: "detail-row",
                        span { class: "label", "{events_count_text}:" }
                        span { class: "value", "{nft_info.event_count}" }
                    }
                    div { class: "detail-row",
                        span { class: "label", "{created_at_text}:" }
                        span { class: "value", "{nft_info.created_at}" }
                    }
                }

                // Estado de actividad
                div { class: "nft-status",
                    if nft_info.is_active {
                        span { class: "status-badge active", "● Activo" }
                    } else {
                        span { class: "status-badge inactive", "● Inactivo" }
                    }
                }
            }

            // Footer con acciones
            div { class: "nft-actions",
                Button {
                    onclick: move |_| {
                        // TODO: Mostrar modal con detalles completos
                    },
                    class: "btn btn-outline btn-sm",
                    "📋 {view_details_text}"
                }
                Button {
                    onclick: move |_| {
                        // TODO: Verificar autenticidad con backend
                    },
                    class: "btn btn-primary btn-sm",
                    "✅ {verify_authenticity_text}"
                }
                if let Some(url) = nft_info.blockchain_url {
                    a {
                        href: "{url}",
                        target: "_blank",
                        class: "btn btn-ghost btn-sm",
                        "🔗 {blockchain_explorer_text}"
                    }
                }
            }
        }
    }
}

/// Componente para mostrar lista de NFTs
#[component]
pub fn LotNftList(
    producer_wallet: Option<String>,
    on_nft_select: Option<EventHandler<LotNftInfo>>,
) -> Element {
    let mut nft_load_state = use_signal(|| NftLoadState::Loading);
    let lang = use_i18n();

    // Traducciones
    let loading_nfts_text = get_translation(lang(), "blockchain.nft.loading");
    let _no_nfts_found_text = get_translation(lang(), "blockchain.nft.no_nfts_found");
    let error_loading_nfts_text = get_translation(lang(), "blockchain.nft.error_loading");
    let retry_text = get_translation(lang(), "common.retry");

    // Simular carga de NFTs
    use_effect(move || {
        let producer_wallet_clone = producer_wallet.clone();
        wasm_bindgen_futures::spawn_local({
            let mut state = nft_load_state.clone();
            let producer_wallet = producer_wallet_clone;
            async move {
                // Simular delay de carga
                gloo_timers::future::TimeoutFuture::new(2000).await;

                // Datos simulados de NFTs
                let mock_nfts = vec![
                    LotNftInfo {
                        lot_id: "LOT001".to_string(),
                        nft_mint: "nft_mint_LOT001".to_string(),
                        metadata_account: "metadata_LOT001".to_string(),
                        trace_account: "trace_account_LOT001".to_string(),
                        producer_wallet: "producer_wallet_123".to_string(),
                        name: "Lote de Tomates Orgánicos".to_string(),
                        symbol: "KAIROS".to_string(),
                        uri: "https://kairos.ag/nft/LOT001".to_string(),
                        crop_type: "Tomatoes".to_string(),
                        quantity: 850,
                        unit: "kg".to_string(),
                        is_active: true,
                        created_at: "2024-01-15T10:30:00Z".to_string(),
                        event_count: 5,
                        blockchain_url: Some("https://explorer.solana.com/address/trace_account_LOT001?cluster=devnet".to_string()),
                    },
                    LotNftInfo {
                        lot_id: "LOT002".to_string(),
                        nft_mint: "nft_mint_LOT002".to_string(),
                        metadata_account: "metadata_LOT002".to_string(),
                        trace_account: "trace_account_LOT002".to_string(),
                        producer_wallet: "producer_wallet_123".to_string(),
                        name: "Lote de Maíz Premium".to_string(),
                        symbol: "KAIROS".to_string(),
                        uri: "https://kairos.ag/nft/LOT002".to_string(),
                        crop_type: "Corn".to_string(),
                        quantity: 1200,
                        unit: "kg".to_string(),
                        is_active: true,
                        created_at: "2024-01-20T14:45:00Z".to_string(),
                        event_count: 3,
                        blockchain_url: Some("https://explorer.solana.com/address/trace_account_LOT002?cluster=devnet".to_string()),
                    },
                ];

                // Filtrar por productor si se especifica
                let filtered_nfts: Vec<LotNftInfo> = if let Some(wallet) = producer_wallet {
                    mock_nfts.into_iter()
                        .filter(|nft| nft.producer_wallet == wallet)
                        .collect()
                } else {
                    mock_nfts
                };

                // TODO: Reemplazar con llamada real al backend
                // match call_backend_api().await {
                //     Ok(nfts) => state.set(NftLoadState::Loaded(nfts)),
                //     Err(e) => state.set(NftLoadState::Error(e.to_string())),
                // }

                // Por ahora, usar datos simulados
                if filtered_nfts.is_empty() {
                    state.set(NftLoadState::Error("No NFTs found".to_string()));
                } else {
                    // Para este ejemplo, solo mostramos el primer NFT
                    state.set(NftLoadState::Loaded(filtered_nfts[0].clone()));
                }
            }
        });
    });

    let handle_retry = move |_| {
        nft_load_state.set(NftLoadState::Loading);
        // Re-ejecutar el efecto
    };

    rsx! {
        div { class: "lot-nft-list",
            match nft_load_state() {
                NftLoadState::Loading => rsx! {
                    div { class: "loading-container",
                        Spinner {}
                        p { "{loading_nfts_text}" }
                    }
                },
                NftLoadState::Loaded(nft_info) => rsx! {
                    LotNftCard {
                        nft_info: nft_info.clone(),
                    }
                },
                NftLoadState::Error(error) => rsx! {
                    div { class: "error-container",
                        div { class: "error-icon", "❌" }
                        h3 { "{error_loading_nfts_text}" }
                        p { "{error}" }
                        Button {
                            onclick: handle_retry,
                            class: "btn btn-primary",
                            "🔄 {retry_text}"
                        }
                    }
                }
            }
        }
    }
}

/// Componente para mostrar modal de detalles de NFT
#[component]
pub fn LotNftDetailsModal(
    nft_info: Option<LotNftInfo>,
    is_open: bool,
    on_close: EventHandler<()>,
) -> Element {
    let lang = use_i18n();

    // Traducciones
    let modal_title = get_translation(lang(), "blockchain.nft.details_modal.title");
    let close_text = get_translation(lang(), "common.close");
    let blockchain_info_text = get_translation(lang(), "blockchain.nft.details_modal.blockchain_info");
    let metadata_info_text = get_translation(lang(), "blockchain.nft.details_modal.metadata_info");

    rsx! {
        if let Some(nft) = nft_info {
            crate::components::common::Modal {
                title: modal_title,
                open: is_open,
                on_close: on_close,
                footer: Some(rsx! {
                    Button {
                        onclick: move |_| on_close.call(()),
                        class: "btn btn-primary",
                        "{close_text}"
                    }
                }),

                div { class: "nft-details-modal-content",
                    // Información básica
                    div { class: "section",
                        h4 { "Información del Lote" }
                        div { class: "info-grid",
                            div { class: "info-item",
                                span { class: "label", "ID del Lote:" }
                                span { class: "value", "{nft.lot_id}" }
                            }
                            div { class: "info-item",
                                span { class: "label", "Nombre:" }
                                span { class: "value", "{nft.name}" }
                            }
                            div { class: "info-item",
                                span { class: "label", "Tipo de Cultivo:" }
                                span { class: "value", "{nft.crop_type}" }
                            }
                            div { class: "info-item",
                                span { class: "label", "Cantidad:" }
                                span { class: "value", "{nft.quantity} {nft.unit}" }
                            }
                            div { class: "info-item",
                                span { class: "label", "Productor:" }
                                span { class: "value wallet-address", "{nft.producer_wallet}" }
                            }
                            div { class: "info-item",
                                span { class: "label", "Eventos Registrados:" }
                                span { class: "value", "{nft.event_count}" }
                            }
                        }
                    }

                    // Información blockchain
                    div { class: "section",
                        h4 { "{blockchain_info_text}" }
                        div { class: "info-grid",
                            div { class: "info-item",
                                span { class: "label", "NFT Mint:" }
                                span { class: "value address", "{nft.nft_mint}" }
                            }
                            div { class: "info-item",
                                span { class: "label", "Metadata Account:" }
                                span { class: "value address", "{nft.metadata_account}" }
                            }
                            div { class: "info-item",
                                span { class: "label", "Trace Account:" }
                                span { class: "value address", "{nft.trace_account}" }
                            }
                            if let Some(url) = nft.blockchain_url {
                                div { class: "info-item full-width",
                                    span { class: "label", "Blockchain Explorer:" }
                                    a {
                                        href: "{url}",
                                        target: "_blank",
                                        class: "value link",
                                        "{url}"
                                    }
                                }
                            }
                        }
                    }

                    // Metadata adicional
                    div { class: "section",
                        h4 { "{metadata_info_text}" }
                        div { class: "metadata-display",
                            div { class: "metadata-item",
                                span { class: "label", "URI:" }
                                span { class: "value", "{nft.uri}" }
                            }
                            div { class: "metadata-item",
                                span { class: "label", "Símbolo:" }
                                span { class: "value", "{nft.symbol}" }
                            }
                            div { class: "metadata-item",
                                span { class: "label", "Estado:" }
                                span { class: "value",
                                    if nft.is_active { "Activo" } else { "Inactivo" }
                                }
                            }
                            div { class: "metadata-item",
                                span { class: "label", "Creado:" }
                                span { class: "value", "{nft.created_at}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
