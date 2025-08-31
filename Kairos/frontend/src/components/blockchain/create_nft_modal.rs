//! Modal para crear NFTs de lotes agrícolas
//!
//! Permite a los productores tokenizar sus lotes en la blockchain

use dioxus::prelude::*;
use crate::hooks::use_i18n;
use crate::i18n::translations::get_translation;
use crate::components::common::{Modal, Input, Button, Spinner};

/// Datos de un lote para crear NFT
#[derive(Clone, PartialEq)]
pub struct LotForNft {
    pub id: String,
    pub code: String,
    pub product_name: String,
    pub estimated_quantity: f64,
    pub unit: String,
    pub crop_type: String,
    pub farm_location: String,
}

/// Estado del proceso de creación de NFT
#[derive(Clone, PartialEq)]
pub enum NftCreationState {
    Form,
    Processing,
    Success(NftCreationResult),
    Error(String),
}

/// Resultado de creación de NFT
#[derive(Clone, PartialEq)]
pub struct NftCreationResult {
    pub nft_mint: String,
    pub metadata_account: String,
    pub transaction_signature: String,
    pub blockchain_url: String,
}

/// Modal para crear NFT de lote agrícola
#[component]
pub fn CreateLotNftModal(
    lot: LotForNft,
    is_open: bool,
    on_close: EventHandler<()>,
    on_success: EventHandler<NftCreationResult>,
) -> Element {
    let mut creation_state = use_signal(|| NftCreationState::Form);
    let mut nft_name = use_signal(|| format!("NFT {}", lot.code));
    let mut nft_symbol = use_signal(|| "KAIROS".to_string());
    let mut nft_uri = use_signal(|| format!("https://kairos.ag/nft/{}", lot.code));
    let mut harvest_date = use_signal(|| chrono::Utc::now().format("%Y-%m-%d").to_string());
    let lang = use_i18n();

    // Resetear estado cuando se abre el modal
    let lot_clone = lot.clone();
    use_effect(move || {
        if is_open {
            creation_state.set(NftCreationState::Form);
            nft_name.set(format!("NFT {}", lot_clone.code));
            nft_symbol.set("KAIROS".to_string());
            nft_uri.set(format!("https://kairos.ag/nft/{}", lot_clone.code));
            harvest_date.set(chrono::Utc::now().format("%Y-%m-%d").to_string());
        }
    });

    // Traducciones
    let modal_title = get_translation(lang(), "blockchain.nft.create_modal.title");
    let name_label = get_translation(lang(), "blockchain.nft.create_modal.name");
    let symbol_label = get_translation(lang(), "blockchain.nft.create_modal.symbol");
    let uri_label = get_translation(lang(), "blockchain.nft.create_modal.uri");
    let harvest_date_label = get_translation(lang(), "blockchain.nft.create_modal.harvest_date");
    let processing_text = get_translation(lang(), "blockchain.nft.create_modal.processing");
    let success_text = get_translation(lang(), "blockchain.nft.create_modal.success");
    let error_text = get_translation(lang(), "blockchain.nft.create_modal.error");
    let create_nft_text = get_translation(lang(), "blockchain.nft.create_modal.create_nft");
    let cancel_text = get_translation(lang(), "common.cancel");
    let close_text = get_translation(lang(), "common.close");

    let lot_for_closure = lot.clone();
    let handle_create_nft = move |_| {
        creation_state.set(NftCreationState::Processing);

        // Simulación del proceso de creación de NFT
        let _nft_name_val = nft_name();
        let _nft_symbol_val = nft_symbol();
        let _nft_uri_val = nft_uri();
        let _harvest_date_val = harvest_date();
        let lot_clone = lot_for_closure.clone();
        let mut state = creation_state.clone();

        wasm_bindgen_futures::spawn_local(async move {
            // Simular delay de procesamiento blockchain
            gloo_timers::future::TimeoutFuture::new(4000).await;

            // Simular resultado exitoso
            let mock_result = NftCreationResult {
                nft_mint: format!("nft_mint_{}", lot_clone.code),
                metadata_account: format!("metadata_{}", lot_clone.code),
                transaction_signature: format!("txn_{}_nft", lot_clone.code),
                blockchain_url: "https://explorer.solana.com/tx/mock_transaction?cluster=devnet".to_string(),
            };

            state.set(NftCreationState::Success(mock_result.clone()));
            on_success.call(mock_result);
        });
    };

    let mut handle_close = move |_| {
        creation_state.set(NftCreationState::Form);
        on_close.call(());
    };

    let can_create = !nft_name().is_empty() &&
                     !nft_symbol().is_empty() &&
                     !nft_uri().is_empty() &&
                     !harvest_date().is_empty();

    rsx! {
        Modal {
            title: modal_title,
            open: is_open,
            on_close: handle_close,
            footer: Some(rsx! {
                match creation_state() {
                    NftCreationState::Form => rsx! {
                        Button {
                            onclick: move |_| handle_close(()),
                            class: "btn btn-ghost",
                            "{cancel_text}"
                        }
                        Button {
                            onclick: handle_create_nft,
                            class: "btn btn-primary",
                            disabled: !can_create,
                            "🪙 {create_nft_text}"
                        }
                    },
                    NftCreationState::Processing => rsx! {
                        div { class: "processing-footer",
                            Spinner {}
                            span { class: "ml-2", "{processing_text}" }
                        }
                    },
                    NftCreationState::Success(_) => rsx! {
                        Button {
                            onclick: move |_| handle_close(()),
                            class: "btn btn-primary",
                            "{close_text}"
                        }
                    },
                    NftCreationState::Error(_) => rsx! {
                        Button {
                            onclick: move |_| handle_close(()),
                            class: "btn btn-ghost",
                            "{close_text}"
                        }
                        Button {
                            onclick: move |_| creation_state.set(NftCreationState::Form),
                            class: "btn btn-primary",
                            "{get_translation(lang(), \"common.retry\")}"
                        }
                    }
                }
            }),

            div { class: "create-nft-modal-content",
                // Información del lote
                div { class: "lot-info-section",
                    h4 { class: "section-title", "Información del Lote" }
                    div { class: "lot-details",
                        div { class: "detail-row",
                            span { class: "label", "Código:" }
                            span { class: "value", "{lot.code}" }
                        }
                        div { class: "detail-row",
                            span { class: "label", "Producto:" }
                            span { class: "value", "{lot.product_name}" }
                        }
                        div { class: "detail-row",
                            span { class: "label", "Cantidad:" }
                            span { class: "value", "{lot.estimated_quantity} {lot.unit}" }
                        }
                        div { class: "detail-row",
                            span { class: "label", "Tipo de Cultivo:" }
                            span { class: "value", "{lot.crop_type}" }
                        }
                        div { class: "detail-row",
                            span { class: "label", "Ubicación:" }
                            span { class: "value", "{lot.farm_location}" }
                        }
                    }
                }

                // Información del NFT
                div { class: "nft-info-section",
                    h4 { class: "section-title", "Información del NFT" }
                    p { class: "section-description",
                        "Esta información se almacenará de forma inmutable en la blockchain de Solana"
                    }
                }

                match creation_state() {
                    NftCreationState::Form => rsx! {
                        // Formulario de creación de NFT
                        div { class: "nft-form-section",
                            div { class: "form-group",
                                label { "{name_label}" }
                                Input {
                                    value: nft_name(),
                                    oninput: move |ev: dioxus::prelude::FormEvent| nft_name.set(ev.value()),
                                    placeholder: "Ej: NFT Tomates Orgánicos LOT001",
                                    class: "nft-name-input"
                                }
                            }

                            div { class: "form-row",
                                div { class: "form-group",
                                    label { "{symbol_label}" }
                                    Input {
                                        value: nft_symbol(),
                                        oninput: move |ev: dioxus::prelude::FormEvent| nft_symbol.set(ev.value()),
                                        placeholder: "KAIROS",
                                        class: "nft-symbol-input"
                                    }
                                }
                                div { class: "form-group",
                                    label { "{harvest_date_label}" }
                                    Input {
                                        value: harvest_date(),
                                        oninput: move |ev: dioxus::prelude::FormEvent| harvest_date.set(ev.value()),
                                        r#type: "date",
                                        class: "harvest-date-input"
                                    }
                                }
                            }

                            div { class: "form-group",
                                label { "{uri_label}" }
                                Input {
                                    value: nft_uri(),
                                    oninput: move |ev: dioxus::prelude::FormEvent| nft_uri.set(ev.value()),
                                    placeholder: "https://kairos.ag/nft/LOT001",
                                    class: "nft-uri-input"
                                }
                                div { class: "input-help",
                                    "URL donde se almacenarán los metadatos del NFT"
                                }
                            }
                        }
                    },
                    NftCreationState::Processing => rsx! {
                        div { class: "processing-section",
                            Spinner {}
                            p { "{processing_text}" }
                            p { class: "processing-note",
                                "Creando NFT en Solana blockchain..."
                            }
                            div { class: "processing-steps",
                                div { class: "step completed",
                                    "✅ Preparando metadatos del NFT"
                                }
                                div { class: "step active",
                                    "🔄 Mintando token NFT único"
                                }
                                div { class: "step pending",
                                    "⏳ Creando cuenta de trazabilidad"
                                }
                                div { class: "step pending",
                                    "⏳ Confirmando transacción"
                                }
                            }
                        }
                    },
                    NftCreationState::Success(result) => rsx! {
                        div { class: "success-section",
                            div { class: "success-icon", "🎉" }
                            h3 { "{success_text}" }
                            p { "NFT creado exitosamente en la blockchain" }

                            div { class: "nft-result-details",
                                h4 { "Detalles del NFT Creado" }
                                div { class: "result-grid",
                                    div { class: "result-item",
                                        span { class: "label", "NFT Mint:" }
                                        span { class: "value address", "{result.nft_mint}" }
                                    }
                                    div { class: "result-item",
                                        span { class: "label", "Metadata Account:" }
                                        span { class: "value address", "{result.metadata_account}" }
                                    }
                                    div { class: "result-item",
                                        span { class: "label", "Transacción:" }
                                        span { class: "value signature",
                                            "{&result.transaction_signature[..8]}...{&result.transaction_signature[result.transaction_signature.len()-8..]}"
                                        }
                                    }
                                }

                                div { class: "blockchain-actions",
                                    a {
                                        href: "{result.blockchain_url}",
                                        target: "_blank",
                                        class: "btn btn-outline btn-sm",
                                        "🔗 Ver en Blockchain Explorer"
                                    }
                                }
                            }
                        }
                    },
                    NftCreationState::Error(error) => rsx! {
                        div { class: "error-section",
                            div { class: "error-icon", "❌" }
                            h3 { "{error_text}" }
                            p { "{error}" }
                            div { class: "error-help",
                                "Verifica que tengas suficiente SOL en tu wallet y que la conexión blockchain esté funcionando."
                            }
                        }
                    }
                }
            }
        }
    }
}
