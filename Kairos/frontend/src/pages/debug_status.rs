use dioxus::prelude::*;
use crate::components::common::{Card, NotificationBanner, NotificationKind, SkeletonLines};

#[component]
pub fn DebugStatus() -> Element {
    let config = use_signal(|| serde_json::json!({"loading": true}));
    let errors = use_signal(|| serde_json::json!({"loading": true}));
    let metrics = use_signal(|| serde_json::json!({"loading": true}));
    let mut notice: Signal<Option<(NotificationKind, String)>> = use_signal(|| None);

    use_effect(move || {
        let mut config = config;
        let mut errors = errors;
        let mut metrics = metrics;
        wasm_bindgen_futures::spawn_local(async move {
            // GET /debug/config
            if let Ok(resp) = crate::services::fetch_with_auth("GET", "/debug/config", None).await {
                if let Ok(v) = resp.json::<serde_json::Value>().await { config.set(v); }
            }
            // GET /debug/last_errors
            if let Ok(resp) = crate::services::fetch_with_auth("GET", "/debug/last_errors?limit=20", None).await {
                if let Ok(v) = resp.json::<serde_json::Value>().await { errors.set(v); }
            }
            // GET /debug/metrics
            if let Ok(resp) = crate::services::fetch_with_auth("GET", "/debug/metrics?window_minutes=15", None).await {
                if let Ok(v) = resp.json::<serde_json::Value>().await { metrics.set(v); }
            }
        });
    });

    rsx! {
        div { class: "grid grid-3",
            Card { title: Some("Config depuración".into()),
                div { class: "card-body",
                    { if config().get("loading").is_some() { rsx!(
                        SkeletonLines { lines: 6 }
                    ) } else { rsx!(
                        pre { style: "white-space: pre-wrap;", "{serde_json::to_string_pretty(&config()).unwrap_or_default()}" }
                    ) } }
                }
            }
            Card { title: Some("Últimos errores".into()),
                div { class: "card-body",
                    { if errors().get("loading").is_some() { rsx!(
                        SkeletonLines { lines: 8 }
                    ) } else { rsx!(
                        pre { style: "white-space: pre-wrap;", "{serde_json::to_string_pretty(&errors()).unwrap_or_default()}" }
                    ) } }
                }
            }
            Card { title: Some("Métricas (15m)".into()),
                div { class: "card-body",
                    { if metrics().get("loading").is_some() { rsx!(
                        SkeletonLines { lines: 5 }
                    ) } else { rsx!(
                        pre { style: "white-space: pre-wrap;", "{serde_json::to_string_pretty(&metrics()).unwrap_or_default()}" }
                    ) } }
                }
            }
        }
        { if let Some((k, msg)) = notice() { rsx!(NotificationBanner { kind: k.clone(), message: msg.clone(), on_close: move |_| notice.set(None) }) } else { rsx!(div {}) } }
    }
}


