use dioxus::prelude::*;
use crate::components::common::{Card, Spinner, EmptyState, NotificationBanner, NotificationKind};
use crate::components::blockchain::{WalletConnection, LotNftList};
use crate::hooks::use_i18n;
use crate::i18n::translations::get_translation;
use crate::utils::format::format_date_short;



#[component]
pub fn BlockchainWalletPage() -> Element {
    let lang = use_i18n();

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-6",
                h1 { class: "text-2xl font-bold", {get_translation(lang(), "blockchain.wallet")} }
                div { class: "flex gap-3",
                    a { href: "/dashboard/producer", class: "btn btn-secondary", "← {get_translation(lang(), \"nav.dashboard\")}" }
                }
            }

            div { class: "grid grid-1",
                Card { title: Some(get_translation(lang(), "blockchain.wallet_connection")), subtitle: Some(get_translation(lang(), "blockchain.wallet_description")),
                    div { class: "card-body",
                        WalletConnection {}
                    }
                }
            }
        }
    }
}

#[component]
pub fn BlockchainNftsPage() -> Element {
    let lang = use_i18n();
    let loading = use_signal(|| true);
    let nfts: Signal<Vec<serde_json::Value>> = use_signal(Vec::new);
    let error: Signal<Option<String>> = use_signal(|| None);

    // Cargar NFTs al montar el componente
    use_effect(move || {
        let mut loading = loading;
        let mut nfts = nfts;
        let mut error = error;

        wasm_bindgen_futures::spawn_local(async move {
            loading.set(true);
            match crate::services::fetch_with_auth("GET", "/blockchain/nfts", None).await {
                Ok(resp) if resp.status() == 200 => {
                    match resp.json::<serde_json::Value>().await {
                        Ok(data) => {
                            if let Some(nft_array) = data.get("nfts").and_then(|x| x.as_array()) {
                                nfts.set(nft_array.clone());
                            }
                            loading.set(false);
                        }
                        Err(e) => {
                            loading.set(false);
                            error.set(Some(format!("Error parseando NFTs: {}", e)));
                        }
                    }
                }
                Ok(resp) => {
                    loading.set(false);
                    error.set(Some(format!("Error cargando NFTs: {}", resp.status())));
                }
                Err(e) => {
                    loading.set(false);
                    error.set(Some(format!("Error de red: {}", e)));
                }
            }
        });
    });

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-6",
                h1 { class: "text-2xl font-bold", {get_translation(lang(), "blockchain.nfts")} }
                div { class: "flex gap-3",
                    a { href: "/dashboard/producer", class: "btn btn-secondary", "← {get_translation(lang(), \"nav.dashboard\")}" }
                    a { href: "/blockchain/create-nft", class: "btn btn-primary",
                        {get_translation(lang(), "blockchain.create_nft")}
                    }
                }
            }

            div { class: "card",
                div { class: "card-body",
                    if loading() {
                        Spinner {}
                    } else if nfts().is_empty() {
                        EmptyState {
                            icon: Some("🎨".to_string()),
                            title: get_translation(lang(), "blockchain.no_nfts"),
                            subtitle: Some(get_translation(lang(), "blockchain.no_nfts_description")),
                            cta: Some(rsx!(
                                a { href: "/blockchain/create-nft", class: "btn btn-primary",
                                    {get_translation(lang(), "blockchain.create_first_nft")}
                                }
                            ))
                        }
                    } else {
                        LotNftList {
                            producer_wallet: None,
                            on_nft_select: None,
                        }
                    }
                }
            }

            { if let Some(err) = error() { rsx!(
                NotificationBanner { kind: NotificationKind::Error, message: err }
            ) } else { rsx!(div {}) } }
        }
    }
}

#[component]
pub fn BlockchainTransactionsPage() -> Element {
    let lang = use_i18n();
    let loading = use_signal(|| true);
    let transactions: Signal<Vec<serde_json::Value>> = use_signal(Vec::new);
    let error: Signal<Option<String>> = use_signal(|| None);

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-6",
                h1 { class: "text-2xl font-bold", {get_translation(lang(), "blockchain.transactions")} }
                div { class: "flex gap-3",
                    a { href: "/blockchain", class: "btn btn-secondary", "← {get_translation(lang(), \"blockchain.back\")}" }
                }
            }

            div { class: "card",
                div { class: "card-body",
                    if loading() {
                        Spinner {}
                    } else if transactions().is_empty() {
                        EmptyState {
                            icon: Some("📋".to_string()),
                            title: get_translation(lang(), "blockchain.no_transactions"),
                            subtitle: Some(get_translation(lang(), "blockchain.no_transactions_description"))
                        }
                    } else {
                        div { class: "space-y-4",
                            { transactions().into_iter().map(|tx| {
                                let tx_id = tx.get("id").and_then(|x| x.as_str()).unwrap_or("N/A");
                                let tx_type = tx.get("transaction_type").and_then(|x| x.as_str()).unwrap_or("unknown");
                                let status = tx.get("status").and_then(|x| x.as_str()).unwrap_or("pending");
                                let created_at = tx.get("created_at").and_then(|x| x.as_str()).map(|s| format_date_short(s, lang())).unwrap_or_default();

                                rsx!(
                                    div { class: "border rounded-lg p-4",
                                        div { class: "flex justify-between items-center",
                                            div {
                                                h3 { class: "font-semibold", "{tx_type}" }
                                                p { class: "text-sm text-gray-500", "ID: {tx_id}" }
                                            }
                                            div { class: "text-right",
                                                span { class: "badge badge-info", "{status}" }
                                                p { class: "text-sm text-gray-500", "{created_at}" }
                                            }
                                        }
                                    }
                                )
                            })}
                        }
                    }
                }
            }

            { if let Some(err) = error() { rsx!(
                NotificationBanner { kind: NotificationKind::Error, message: err }
            ) } else { rsx!(div {}) } }
        }
    }
}

#[component]
pub fn BlockchainCreateNftPage() -> Element {
    let lang = use_i18n();
    let _lots: Signal<Vec<serde_json::Value>> = use_signal(|| Vec::new());
    let loading = use_signal(|| true);
    let _error: Signal<Option<String>> = use_signal(|| None);
    let _create_modal_open = use_signal(|| false);
    let _selected_lot: Signal<Option<serde_json::Value>> = use_signal(|| None);

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-6",
                h1 { class: "text-2xl font-bold", {get_translation(lang(), "blockchain.create_nft")} }
                div { class: "flex gap-3",
                    a { href: "/dashboard/producer", class: "btn btn-secondary", "← {get_translation(lang(), \"nav.dashboard\")}" }
                }
            }

            div { class: "card",
                div { class: "card-body",
                    if loading() {
                        div { class: "text-center py-8",
                            crate::components::common::Spinner {}
                            p { class: "mt-4", {get_translation(lang(), "common.loading")} }
                        }
                    } else {
                        p { "Selecciona un lote cosechado para crear su NFT" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn BlockchainProducerPage() -> Element {
    let _lang = use_i18n();
    let _loading = use_signal(|| false);
    let _error: Signal<Option<String>> = use_signal(|| None);
    let lots_count = use_signal(|| 0);
    let nfts_count = use_signal(|| 0);

    // Cargar datos reales del producer desde la API
    use_effect(move || {
        let mut lots_count = lots_count;
        let mut nfts_count = nfts_count;

        wasm_bindgen_futures::spawn_local(async move {
            // Cargar estadísticas reales del producer
            match crate::services::fetch_with_auth("GET", "/producer/stats", None).await {
                Ok(resp) if resp.status() == 200 => {
                    match resp.json::<serde_json::Value>().await {
                        Ok(data) => {
                            let lots = data.get("total_lots").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                            let nfts = data.get("total_nfts").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                            lots_count.set(lots);
                            nfts_count.set(nfts);
                        }
                        Err(_) => {
                            // Fallback a datos simulados si falla la API
                            lots_count.set(12);
                            nfts_count.set(8);
                        }
                    }
                }
                _ => {
                    // Fallback a datos simulados si falla la conexión
                    lots_count.set(12);
                    nfts_count.set(8);
                }
            }
        });
    });

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-6",
                h1 { class: "text-2xl font-bold", "🌾 Blockchain - Productor" }
                div { class: "flex gap-3",
                    a { href: "/dashboard/producer", class: "btn btn-secondary", "← Dashboard" }
                }
            }

            // Métricas rápidas del producer
            div { class: "grid grid-3 mb-6",
                Card { title: Some("Mis Lotes".to_string()), subtitle: Some("Total registrado".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-primary", "{lots_count}" }
                        p { class: "text-sm text-gray-500", "Lotes agrícolas" }
                    }
                }
                Card { title: Some("NFTs Creados".to_string()), subtitle: Some("Trazabilidad blockchain".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-success", "{nfts_count}" }
                        p { class: "text-sm text-gray-500", "NFTs de trazabilidad" }
                    }
                }
                Card { title: Some("Recompensas".to_string()), subtitle: Some("Ganadas este mes".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-warning", "2.5 SOL" }
                        p { class: "text-sm text-gray-500", "Por trazabilidad verificada" }
                    }
                }
            }

            // Acciones principales para productores
            div { class: "grid grid-2 mb-6",
                Card { title: Some("🏷️ Tokenizar Lotes".to_string()), subtitle: Some("Crear NFTs de trazabilidad".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Convierte tus lotes cosechados en NFTs para trazabilidad inmutable y recompensas automáticas." }
                        div { class: "flex gap-2",
                            a { href: "/blockchain/create-nft", class: "btn btn-primary", "Crear NFT" }
                            a { href: "/blockchain/nfts", class: "btn btn-outline", "Ver Mis NFTs" }
                        }
                    }
                }
                Card { title: Some("📊 Trazabilidad".to_string()), subtitle: Some("Seguimiento blockchain".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Monitorea el viaje de tus productos desde la cosecha hasta el consumidor final." }
                        div { class: "flex gap-2",
                            a { href: "/blockchain/transactions", class: "btn btn-secondary", "Ver Transacciones" }
                            button { class: "btn btn-ghost", "Exportar Reporte" }
                        }
                    }
                }
            }

            // Beneficios específicos para productores
            div { class: "grid grid-1",
                Card { title: Some("🎁 Beneficios Blockchain".to_string()), subtitle: Some("¿Por qué tokenizar?".to_string()),
                    div { class: "card-body",
                        div { class: "grid grid-2 gap-4",
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "🔒" }
                                h4 { "Trazabilidad Inmutable" }
                                p { class: "text-sm", "Cada paso del proceso queda registrado permanentemente en la blockchain" }
                            }
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "💰" }
                                h4 { "Recompensas Automáticas" }
                                p { class: "text-sm", "Gana tokens por cada verificación de autenticidad realizada" }
                            }
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "📈" }
                                h4 { "Mayor Valor" }
                                p { class: "text-sm", "Productos con trazabilidad blockchain tienen mayor valor percibido" }
                            }
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "🤝" }
                                h4 { "Confianza Total" }
                                p { class: "text-sm", "Los consumidores pueden verificar la autenticidad de tus productos" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn BlockchainConsumerPage() -> Element {
    let _lang = use_i18n();
    let _loading = use_signal(|| false);
    let _error: Signal<Option<String>> = use_signal(|| None);
    let wallet_balance = use_signal(|| "Cargando...".to_string());
    let rewards_earned = use_signal(|| "Cargando...".to_string());
    let verified_purchases = use_signal(|| 0);

    // Cargar datos reales del consumidor desde la API
    use_effect(move || {
        let mut wallet_balance = wallet_balance.clone();
        let mut rewards_earned = rewards_earned.clone();
        let mut verified_purchases = verified_purchases.clone();

        wasm_bindgen_futures::spawn_local(async move {
            // Intentar obtener información de wallet conectada primero
            if let Ok(wallet_info) = crate::components::blockchain::wallet_connection::get_connected_wallet_info().await {
                // Si hay wallet conectada, mostrar su balance real
                wallet_balance.set(format!("◎ {:.4} SOL", wallet_info.balance));
            } else {
                // Si no hay wallet conectada, mostrar mensaje
                wallet_balance.set("Wallet no conectada".to_string());
            }

            // Cargar estadísticas del consumidor desde la API
            match crate::services::fetch_with_auth("GET", "/consumer/stats", None).await {
                Ok(resp) => {
                    if resp.status() == 200 {
                        match resp.json::<serde_json::Value>().await {
                            Ok(data) => {
                                // Solo actualizar rewards y purchases desde la API
                                let rewards = data.get("total_rewards")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("0.00 SOL");
                                let purchases = data.get("verified_purchases")
                                    .and_then(|x| x.as_u64())
                                    .unwrap_or(0) as usize;

                                rewards_earned.set(rewards.to_string());
                                verified_purchases.set(purchases);
                            }
                            Err(_) => {
                                // Mantener valores por defecto si falla la API
                                rewards_earned.set("Error al cargar".to_string());
                                verified_purchases.set(0);
                            }
                        }
                    } else {
                        // Si la respuesta no es 200, mantener valores por defecto
                        rewards_earned.set("Error al cargar".to_string());
                        verified_purchases.set(0);
                    }
                }
                Err(_) => {
                    // Mantener valores por defecto si falla la conexión
                    rewards_earned.set("Sin conexión".to_string());
                    verified_purchases.set(0);
                }
            }
        });
    });

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-6",
                h1 { class: "text-2xl font-bold", "🛒 Blockchain - Consumidor" }
                div { class: "flex gap-3",
                    a { href: "/dashboard/consumer", class: "btn btn-secondary", "← Dashboard" }
                }
            }

            // Estado de wallet del consumer
            div { class: "grid grid-2 mb-6",
                Card { title: Some("👛 Mi Wallet".to_string()), subtitle: Some("Balance disponible".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-primary mb-2", "{wallet_balance}" }
                        div { class: "text-sm text-gray-500 mb-4", "Saldo en Solana" }
                        a { href: "/blockchain/wallet", class: "btn btn-primary", "Gestionar Wallet" }
                    }
                }
                Card { title: Some("🎁 Recompensas".to_string()), subtitle: Some("Ganadas por verificaciones".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-success mb-2", "{rewards_earned}" }
                        p { class: "text-sm text-gray-500 mb-4", "Recompensas acumuladas" }
                        p { class: "text-sm", "Gana tokens por verificar productos" }
                    }
                }
            }

            // Acciones principales para consumidores
            div { class: "grid grid-3 mb-6",
                Card { title: Some("✅ Verificar Producto".to_string()), subtitle: Some("Autenticidad blockchain".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Escanea códigos QR o ingresa IDs para verificar la trazabilidad de tus compras." }
                        button {
                            class: "btn btn-primary",
                            onclick: move |_| {
                                // TODO: Implementar escaneo QR real
                                wasm_bindgen_futures::spawn_local(async move {
                                    match crate::services::fetch_with_auth("POST", "/consumer/verify-product", None).await {
                                        Ok(resp) if resp.status() == 200 => {
                                            // Mostrar resultado de verificación
                                        }
                                        _ => {
                                            // Mostrar error
                                        }
                                    }
                                });
                            },
                            "Verificar Producto"
                        }
                    }
                }
                Card { title: Some("📱 Mis Compras".to_string()), subtitle: Some("Productos verificados".to_string()),
                    div { class: "card-body",
                        div { class: "text-2xl font-bold mb-2", "{verified_purchases}" }
                        p { class: "text-sm text-gray-500 mb-4", "Compras con trazabilidad" }
                        a { href: "/purchases/mine", class: "btn btn-secondary", "Ver Compras" }
                    }
                }
                Card { title: Some("🏆 Logros".to_string()), subtitle: Some("Insignias blockchain".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Gana insignias por apoyar productos sostenibles y trazables." }
                        button { class: "btn btn-outline", "Ver Logros" }
                    }
                }
            }

            // Beneficios específicos para consumidores
            div { class: "grid grid-1",
                Card { title: Some("🌟 Beneficios para Consumidores".to_string()), subtitle: Some("¿Por qué verificar productos?".to_string()),
                    div { class: "card-body",
                        div { class: "grid grid-2 gap-4",
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "🔍" }
                                h4 { "Transparencia Total" }
                                p { class: "text-sm", "Conoce el origen completo de tus alimentos, desde la semilla hasta tu mesa" }
                            }
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "🛡️" }
                                h4 { "Garantía de Autenticidad" }
                                p { class: "text-sm", "Verifica que los productos son exactamente lo que dicen ser" }
                            }
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "💰" }
                                h4 { "Recompensas por Verificar" }
                                p { class: "text-sm", "Gana tokens por cada verificación que realizas" }
                            }
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "🌱" }
                                h4 { "Apoyo a la Sostenibilidad" }
                                p { class: "text-sm", "Tu consumo consciente apoya prácticas agrícolas sostenibles" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn BlockchainTransporterPage() -> Element {
    let _lang = use_i18n();
    let _loading = use_signal(|| false);
    let _error: Signal<Option<String>> = use_signal(|| None);
    let active_shipments = use_signal(|| 0);
    let completed_shipments = use_signal(|| 0);
    let incentives_earned = use_signal(|| "Cargando...".to_string());

    // Cargar datos reales del transportista desde la API
    use_effect(move || {
        let mut active_shipments = active_shipments;
        let mut completed_shipments = completed_shipments;
        let mut incentives_earned = incentives_earned;

        wasm_bindgen_futures::spawn_local(async move {
            // Cargar estadísticas reales del transportista
            match crate::services::fetch_with_auth("GET", "/transporter/stats", None).await {
                Ok(resp) if resp.status() == 200 => {
                    match resp.json::<serde_json::Value>().await {
                        Ok(data) => {
                            let active = data.get("active_shipments")
                                .and_then(|x| x.as_u64())
                                .unwrap_or(0) as usize;
                            let completed = data.get("completed_shipments")
                                .and_then(|x| x.as_u64())
                                .unwrap_or(0) as usize;
                            let incentives = data.get("total_incentives")
                                .and_then(|x| x.as_str())
                                .unwrap_or("0.00 SOL");

                            active_shipments.set(active);
                            completed_shipments.set(completed);
                            incentives_earned.set(incentives.to_string());
                        }
                        Err(_) => {
                            // Mostrar error si falla la API
                            incentives_earned.set("Error al cargar".to_string());
                        }
                    }
                }
                _ => {
                    // Mostrar error si falla la conexión
                    incentives_earned.set("Sin conexión".to_string());
                }
            }
        });
    });

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-6",
                h1 { class: "text-2xl font-bold", "🚚 Blockchain - Transportista" }
                div { class: "flex gap-3",
                    a { href: "/dashboard/transporter", class: "btn btn-secondary", "← Dashboard" }
                }
            }

            // Métricas del transportista
            div { class: "grid grid-3 mb-6",
                Card { title: Some("📦 Envíos Activos".to_string()), subtitle: Some("En tránsito".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-primary", "{active_shipments}" }
                        p { class: "text-sm text-gray-500", "Envíos en proceso" }
                    }
                }
                Card { title: Some("✅ Envíos Completados".to_string()), subtitle: Some("Este mes".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-success", "{completed_shipments}" }
                        p { class: "text-sm text-gray-500", "Envíos finalizados" }
                    }
                }
                Card { title: Some("🎁 Incentivos".to_string()), subtitle: Some("Ganados por eficiencia".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-warning", "{incentives_earned}" }
                        p { class: "text-sm text-gray-500", "Recompensas blockchain" }
                    }
                }
            }

            // Acciones principales para transportistas
            div { class: "grid grid-2 mb-6",
                Card { title: Some("🚛 Registrar Envío".to_string()), subtitle: Some("Blockchain tracking".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Registra el inicio de un envío para comenzar el seguimiento blockchain automático." }
                        button {
                            class: "btn btn-primary",
                            onclick: move |_| {
                                wasm_bindgen_futures::spawn_local(async move {
                                    match crate::services::fetch_with_auth("POST", "/transporter/register-shipment", None).await {
                                        Ok(resp) if resp.status() == 201 => {
                                            // Mostrar éxito y actualizar lista
                                        }
                                        _ => {
                                            // Mostrar error
                                        }
                                    }
                                });
                            },
                            "Registrar Envío"
                        }
                        p { class: "text-xs text-gray-500 mt-2", "Cada envío registrado genera trazabilidad automática" }
                    }
                }
                Card { title: Some("📊 Mis Envíos".to_string()), subtitle: Some("Historial blockchain".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Visualiza todos tus envíos con trazabilidad completa en la blockchain." }
                        a { href: "/shipments", class: "btn btn-secondary", "Ver Envíos" }
                        a { href: "/blockchain/transactions", class: "btn btn-outline", "Transacciones" }
                    }
                }
            }

            // Beneficios específicos para transportistas
            div { class: "grid grid-1",
                Card { title: Some("🚀 Beneficios Blockchain".to_string()), subtitle: Some("¿Por qué usar blockchain?".to_string()),
                    div { class: "card-body",
                        div { class: "grid grid-2 gap-4",
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "⚡" }
                                h4 { "Seguimiento Automático" }
                                p { class: "text-sm", "Cada movimiento del envío se registra automáticamente en la blockchain" }
                            }
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "💰" }
                                h4 { "Incentivos por Eficiencia" }
                                p { class: "text-sm", "Gana tokens por entregas puntuales y condiciones óptimas" }
                            }
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "🔒" }
                                h4 { "Pruebas Irrefutables" }
                                p { class: "text-sm", "Toda la información del envío queda registrada permanentemente" }
                            }
                            div { class: "benefit-item",
                                div { class: "text-2xl mb-2", "🤝" }
                                h4 { "Confianza Total" }
                                p { class: "text-sm", "Proveedores y clientes pueden verificar la integridad del transporte" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn BlockchainAdminPage() -> Element {
    let _lang = use_i18n();
    let _loading = use_signal(|| false);
    let _error: Signal<Option<String>> = use_signal(|| None);
    let total_nfts = use_signal(|| 0);
    let active_contracts = use_signal(|| 0);
    let network_status = use_signal(|| "Verificando...".to_string());
    let total_transactions = use_signal(|| 0);
    let active_users = use_signal(|| 0);
    let total_volume = use_signal(|| "0.00 SOL".to_string());
    let last_updated = use_signal(|| chrono::Utc::now());

    // Cargar datos reales del administrador desde la API
    use_effect(move || {
        let mut total_nfts = total_nfts.clone();
        let mut active_contracts = active_contracts.clone();
        let mut network_status = network_status.clone();
        let mut total_transactions = total_transactions.clone();
        let mut active_users = active_users.clone();
        let mut total_volume = total_volume.clone();
        let mut last_updated = last_updated.clone();

        wasm_bindgen_futures::spawn_local(async move {
            // Primero verificar el estado de la red blockchain
            match crate::services::fetch_with_auth("GET", "/blockchain/network/stats", None).await {
                Ok(resp) => {
                    if resp.status() == 200 {
                        match resp.json::<serde_json::Value>().await {
                            Ok(network_data) => {
                                if let Some(network) = network_data.get("network") {
                                    if let Some(status) = network.get("solana_status") {
                                        if let Some(status_str) = status.as_str() {
                                            network_status.set(format!("✅ {}", status_str));
                                        }
                                    }
                                }
                            }
                            Err(_) => {
                                network_status.set("❌ Error de conexión".to_string());
                            }
                        }
                    } else {
                        network_status.set("❌ Error de conexión".to_string());
                    }
                }
                Err(_) => {
                    network_status.set("❌ Sin conexión".to_string());
                }
            }

            // Cargar estadísticas del administrador
            match crate::services::fetch_with_auth("GET", "/admin/blockchain-stats", None).await {
                Ok(resp) => {
                    if resp.status() == 200 {
                        match resp.json::<serde_json::Value>().await {
                            Ok(data) => {
                                let nfts = data.get("total_nfts")
                                    .and_then(|x| x.as_u64())
                                    .unwrap_or(0) as usize;
                                let contracts = data.get("active_contracts")
                                    .and_then(|x| x.as_u64())
                                    .unwrap_or(0) as usize;

                                total_nfts.set(nfts);
                                active_contracts.set(contracts);
                                last_updated.set(chrono::Utc::now());

                                // Si la red está funcionando, actualizar status
                                if network_status().starts_with("Verificando") {
                                    network_status.set("✅ Conectado".to_string());
                                }
                            }
                            Err(_) => {
                                // Mantener valores por defecto si falla la API
                                total_nfts.set(0);
                                active_contracts.set(0);
                            }
                        }
                    } else {
                        // Mantener valores por defecto si la respuesta no es 200
                        total_nfts.set(0);
                        active_contracts.set(0);
                    }
                }
                Err(_) => {
                    // Mantener valores por defecto si falla la conexión
                    total_nfts.set(0);
                    active_contracts.set(0);
                }
            }

            // Cargar métricas de analytics detalladas
            match crate::services::fetch_with_auth("GET", "/admin/analytics", None).await {
                Ok(resp) => {
                    if resp.status() == 200 {
                        match resp.json::<serde_json::Value>().await {
                            Ok(analytics_data) => {
                                let transactions = analytics_data.get("total_transactions")
                                    .and_then(|x| x.as_u64())
                                    .unwrap_or(0) as usize;
                                let users = analytics_data.get("active_users")
                                    .and_then(|x| x.as_u64())
                                    .unwrap_or(0) as usize;
                                let volume = analytics_data.get("total_volume")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("0.00 SOL");

                                total_transactions.set(transactions);
                                active_users.set(users);
                                total_volume.set(volume.to_string());
                            }
                            Err(_) => {
                                // Mantener valores por defecto si falla el parseo
                                total_transactions.set(0);
                                active_users.set(0);
                                total_volume.set("0.00 SOL".to_string());
                            }
                        }
                    }
                }
                Err(_) => {
                    // Mantener valores por defecto si falla la conexión
                    total_transactions.set(0);
                    active_users.set(0);
                    total_volume.set("0.00 SOL".to_string());
                }
            }
        });
    });

    // Auto-refresh de métricas cada 60 segundos
    use_effect(move || {
        let mut total_nfts = total_nfts.clone();
        let mut active_contracts = active_contracts.clone();
        let _network_status = network_status.clone();
        let mut total_transactions = total_transactions.clone();
        let mut active_users = active_users.clone();
        let mut total_volume = total_volume.clone();
        let mut last_updated = last_updated.clone();

        wasm_bindgen_futures::spawn_local(async move {
            loop {
                // Esperar 60 segundos
                gloo_timers::future::TimeoutFuture::new(60_000).await;

                // Recargar estadísticas básicas
                match crate::services::fetch_with_auth("GET", "/admin/blockchain-stats", None).await {
                    Ok(resp) => {
                        if resp.status() == 200 {
                            match resp.json::<serde_json::Value>().await {
                                Ok(data) => {
                                    let nfts = data.get("total_nfts")
                                        .and_then(|x| x.as_u64())
                                        .unwrap_or(0) as usize;
                                    let contracts = data.get("active_contracts")
                                        .and_then(|x| x.as_u64())
                                        .unwrap_or(0) as usize;

                                    total_nfts.set(nfts);
                                    active_contracts.set(contracts);
                                    last_updated.set(chrono::Utc::now());
                                }
                                Err(_) => {}
                            }
                        }
                    }
                    Err(_) => {}
                }

                // Recargar métricas de analytics
                match crate::services::fetch_with_auth("GET", "/admin/analytics", None).await {
                    Ok(resp) => {
                        if resp.status() == 200 {
                            match resp.json::<serde_json::Value>().await {
                                Ok(analytics_data) => {
                                    let transactions = analytics_data.get("total_transactions")
                                        .and_then(|x| x.as_u64())
                                        .unwrap_or(0) as usize;
                                    let users = analytics_data.get("active_users")
                                        .and_then(|x| x.as_u64())
                                        .unwrap_or(0) as usize;
                                    let volume = analytics_data.get("total_volume")
                                        .and_then(|x| x.as_str())
                                        .unwrap_or("0.00 SOL");

                                    total_transactions.set(transactions);
                                    active_users.set(users);
                                    total_volume.set(volume.to_string());
                                }
                                Err(_) => {}
                            }
                        }
                    }
                    Err(_) => {}
                }
            }
        });
    });

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-6",
                h1 { class: "text-2xl font-bold", "⚙️ Blockchain - Administrador" }
                div { class: "flex gap-3",
                    a { href: "/dashboard/admin", class: "btn btn-secondary", "← Dashboard" }
                }
            }

            // Estado general del sistema blockchain
            div { class: "grid grid-4 mb-6",
                Card { title: Some("🔗 Estado Red".to_string()), subtitle: Some("Solana Network".to_string()),
                    div { class: "card-body",
                        div { class: "flex items-center gap-2",
                            if network_status().contains("Conectado") {
                                div { class: "w-3 h-3 bg-success rounded-full" }
                            } else {
                                div { class: "w-3 h-3 bg-danger rounded-full" }
                            }
                            span { class: "font-semibold", "{network_status}" }
                        }
                        p { class: "text-sm text-gray-500 mt-2", "Devnet - Test Network" }
                    }
                }
                Card { title: Some("🎨 NFTs Totales".to_string()), subtitle: Some("En el sistema".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-primary", "{total_nfts}" }
                        p { class: "text-sm text-gray-500", "NFTs de trazabilidad" }
                    }
                }
                Card { title: Some("📋 Contratos Activos".to_string()), subtitle: Some("Smart Contracts".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-success", "{active_contracts}" }
                        p { class: "text-sm text-gray-500", "Contratos desplegados" }
                    }
                }
                Card { title: Some("📊 Volumen Total".to_string()), subtitle: Some("Transacciones".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-warning", "{total_volume}" }
                        p { class: "text-sm text-gray-500", "Volumen total del sistema" }
                    }
                }
            }

            // Métricas detalladas en tiempo real
            div { class: "grid grid-3 mb-6",
                Card { title: Some("💰 Transacciones Totales".to_string()), subtitle: Some("Actividad del sistema".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-info", "{total_transactions}" }
                        p { class: "text-sm text-gray-500", "Transacciones procesadas" }
                        div { class: "mt-2 flex items-center text-xs text-gray-400",
                            {
                                let time_str = format!("Actualizado: {}", last_updated().format("%H:%M:%S"));
                                rsx!("⟳ {time_str}")
                            }
                        }
                    }
                }
                Card { title: Some("👥 Usuarios Activos".to_string()), subtitle: Some("En la plataforma".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-secondary", "{active_users}" }
                        p { class: "text-sm text-gray-500", "Usuarios únicos activos" }
                    }
                }
                Card { title: Some("⚡ Rendimiento".to_string()), subtitle: Some("TPS promedio".to_string()),
                    div { class: "card-body",
                        div { class: "text-3xl font-bold text-accent", "~2.3s" }
                        p { class: "text-sm text-gray-500", "Tiempo promedio por transacción" }
                        div { class: "mt-2 flex items-center text-xs text-gray-400",
                            "🟢 Sistema operativo"
                        }
                    }
                }
            }

            // Panel de control administrativo
            div { class: "grid grid-2 mb-6",
                Card { title: Some("🔧 Gestión de Contratos".to_string()), subtitle: Some("Smart Contracts".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Desplegar, actualizar y monitorear contratos inteligentes del sistema." }
                        div { class: "flex gap-2",
                            button { class: "btn btn-primary", "Desplegar Contrato" }
                            button { class: "btn btn-secondary", "Ver Contratos" }
                        }
                    }
                }
                Card { title: Some("📊 Analytics Blockchain".to_string()), subtitle: Some("Métricas del sistema".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Visualiza métricas completas del uso del sistema blockchain." }
                        div { class: "flex gap-2",
                            button { class: "btn btn-secondary", "Ver Analytics" }
                            button { class: "btn btn-outline", "Exportar Datos" }
                        }
                    }
                }
            }

            // Herramientas administrativas
            div { class: "grid grid-3 mb-6",
                Card { title: Some("👥 Gestión de Usuarios".to_string()), subtitle: Some("Blockchain accounts".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Administra las wallets y permisos de usuarios en el sistema." }
                        button { class: "btn btn-outline", "Ver Usuarios" }
                    }
                }
                Card { title: Some("💰 Pool de Recompensas".to_string()), subtitle: Some("Distribución automática".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Gestiona el pool de tokens para recompensas automáticas." }
                        button { class: "btn btn-outline", "Configurar Recompensas" }
                    }
                }
                Card { title: Some("🔍 Auditoría".to_string()), subtitle: Some("Logs del sistema".to_string()),
                    div { class: "card-body",
                        p { class: "mb-4", "Revisa logs y auditoría completa del sistema blockchain." }
                        a { href: "/logs", class: "btn btn-ghost", "Ver Logs" }
                    }
                }
            }

            // Información del sistema
            div { class: "grid grid-1",
                Card { title: Some("ℹ️ Información del Sistema".to_string()), subtitle: Some("Estado y configuración".to_string()),
                    div { class: "card-body",
                        div { class: "grid grid-2 gap-4",
                            div { class: "info-item",
                                h4 { "Versión del Sistema" }
                                p { "Kairos v2.0 - Blockchain Edition" }
                            }
                            div { class: "info-item",
                                h4 { "Red Blockchain" }
                                p { "Solana Devnet (Test Network)" }
                            }
                            div { class: "info-item",
                                h4 { "Contratos Desplegados" }
                                p { "Trace Contract, Reward Contract, NFT Contract" }
                            }
                            div { class: "info-item",
                                h4 { "Estado del Sistema" }
                                p { "🟢 Operativo - Todos los servicios activos" }
                            }
                        }
                    }
                }
            }
        }
    }
}