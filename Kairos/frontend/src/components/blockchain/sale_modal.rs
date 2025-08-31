//! Modal para procesar ventas de lotes con blockchain

use dioxus::prelude::*;
use crate::hooks::use_i18n;
use crate::i18n::translations::get_translation;
use crate::components::common::{Modal, Input, Select, Spinner};
use crate::components::blockchain::{BlockchainBadge, BlockchainBadgeType};

/// Datos del lote a vender
#[derive(Clone, PartialEq)]
pub struct LotForSale {
    pub id: String,
    pub code: String,
    pub product_name: String,
    pub estimated_quantity: f64,
    pub unit: String,
}

/// Estado del proceso de venta
#[derive(Clone, PartialEq)]
pub enum SaleState {
    Form,
    Processing,
    Success(String), // signature
    Error(String),
}

/// Modal para venta de lote con blockchain
#[component]
pub fn LotSaleModal(
    lot: LotForSale,
    is_open: bool,
    on_close: EventHandler<()>,
    on_success: EventHandler<String>, // signature
) -> Element {
    let mut sale_state = use_signal(|| SaleState::Form);
    let mut buyer_wallet = use_signal(String::new);
    let mut price = use_signal(String::new);
    let mut currency = use_signal(|| "SOL".to_string());
    let lang = use_i18n();

    // Resetear estado cuando se abre el modal
    use_effect(move || {
        if is_open {
            sale_state.set(SaleState::Form);
            buyer_wallet.set(String::new());
            price.set(String::new());
            currency.set("SOL".to_string());
        }
    });

    // Traducciones
    let modal_title = get_translation(lang(), "blockchain.sale_modal.title");
    let buyer_wallet_label = get_translation(lang(), "blockchain.sale_modal.buyer_wallet");
    let price_label = get_translation(lang(), "blockchain.sale_modal.price");
    let currency_label = get_translation(lang(), "blockchain.sale_modal.currency");
    let processing_text = get_translation(lang(), "blockchain.sale_modal.processing");
    let success_text = get_translation(lang(), "blockchain.sale_modal.success");
    let error_text = get_translation(lang(), "blockchain.sale_modal.error");
    let confirm_sale_text = get_translation(lang(), "blockchain.sale_modal.confirm_sale");
    let cancel_text = get_translation(lang(), "common.cancel");
    let close_text = get_translation(lang(), "common.close");
    let wallet_placeholder = get_translation(lang(), "blockchain.sale_modal.wallet_placeholder");

    let handle_confirm_sale = move |_| {
        sale_state.set(SaleState::Processing);

        // Simulación del proceso de venta
        wasm_bindgen_futures::spawn_local(async move {
            // Simular delay de procesamiento blockchain
            gloo_timers::future::TimeoutFuture::new(3000).await;

            // Simular transacción exitosa
            let mock_signature = "5xKXtg2CW87Qx5T6fL9KQDbHd1F1JnCzq7JRtqNuB7mj";
            sale_state.set(SaleState::Success(mock_signature.to_string()));
            on_success.call(mock_signature.to_string());
        });
    };

    let mut handle_close = move |_| {
        sale_state.set(SaleState::Form);
        on_close.call(());
    };

    let can_confirm = !buyer_wallet().is_empty() &&
                     !price().is_empty() &&
                     buyer_wallet().len() >= 32; // Validación básica de wallet

    rsx! {
        Modal {
            title: modal_title,
            open: is_open,
            on_close: handle_close,
            footer: Some(rsx! {
                match sale_state() {
                    SaleState::Form => rsx! {
                        button {
                            onclick: move |_| handle_close(()),
                            class: "btn btn-ghost",
                            {cancel_text}
                        }
                        button {
                            onclick: handle_confirm_sale,
                            class: "btn btn-primary",
                            disabled: !can_confirm,
                            {confirm_sale_text}
                        }
                    },
                    SaleState::Processing => rsx! {
                        div { class: "processing-footer",
                            Spinner {}
                            span { class: "ml-2", "{processing_text}" }
                        }
                    },
                    SaleState::Success(_) => rsx! {
                        button {
                            onclick: move |_| handle_close(()),
                            class: "btn btn-primary",
                            {close_text}
                        }
                    },
                    SaleState::Error(_) => rsx! {
                        button {
                            onclick: move |_| handle_close(()),
                            class: "btn btn-ghost",
                            {close_text}
                        }
                        button {
                            onclick: move |_| sale_state.set(SaleState::Form),
                            class: "btn btn-primary",
                            {get_translation(lang(), "common.retry")}
                        }
                    }
                }
            }),

            div { class: "sale-modal-content",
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
                    }
                }

                // Estado de blockchain
                div { class: "blockchain-status-section",
                    h4 { class: "section-title", "Estado Blockchain" }
                    BlockchainBadge { badge_type: BlockchainBadgeType::Available }
                    span { class: "status-text", "Blockchain disponible para transacción" }
                }

                match sale_state() {
                    SaleState::Form => rsx! {
                        // Formulario de venta
                        div { class: "sale-form-section",
                            h4 { class: "section-title", "Detalles de Venta" }

                            div { class: "form-group",
                                label { "{buyer_wallet_label}" }
                                Input {
                                    value: buyer_wallet(),
                                    oninput: move |ev: dioxus::prelude::FormEvent| buyer_wallet.set(ev.value()),
                                    placeholder: wallet_placeholder,
                                    class: "wallet-input"
                                }
                                if !buyer_wallet().is_empty() && buyer_wallet().len() < 32 {
                                    div { class: "input-error",
                                        "Dirección de wallet inválida"
                                    }
                                }
                            }

                            div { class: "form-row",
                                div { class: "form-group",
                                    label { "{price_label}" }
                                    Input {
                                        value: price(),
                                        oninput: move |ev: dioxus::prelude::FormEvent| price.set(ev.value()),
                                        placeholder: "0.00",
                                        r#type: "number",
                                        step: "0.01"
                                    }
                                }
                                div { class: "form-group",
                                    label { "{currency_label}" }
                                    Select {
                                        value: currency(),
                                        oninput: move |ev: dioxus::prelude::FormEvent| currency.set(ev.value()),
                                        option { value: "SOL", "SOL" }
                                        option { value: "USDC", "USDC" }
                                    }
                                }
                            }
                        }
                    },
                    SaleState::Processing => rsx! {
                        div { class: "processing-section",
                            Spinner {}
                            p { "{processing_text}" }
                            p { class: "processing-note",
                                "Procesando transacción en Solana blockchain..."
                            }
                        }
                    },
                    SaleState::Success(signature) => rsx! {
                        div { class: "success-section",
                            div { class: "success-icon", "✅" }
                            h3 { "{success_text}" }
                            p { "Transacción completada exitosamente" }
                            div { class: "transaction-details",
                                div { class: "detail-row",
                                    span { class: "label", "Signature:" }
                                    span { class: "value signature",
                                        "{&signature[..8]}...{&signature[signature.len()-8..]}"
                                    }
                                }
                            }
                        }
                    },
                    SaleState::Error(error) => rsx! {
                        div { class: "error-section",
                            div { class: "error-icon", "❌" }
                            h3 { "{error_text}" }
                            p { "{error}" }
                        }
                    }
                }
            }
        }
    }
}
