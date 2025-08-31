use dioxus::prelude::*;

fn ui_dev_enabled() -> bool {
    if let Some(win) = web_sys::window() {
        if let Ok(Some(storage)) = win.local_storage() {
            return storage.get_item("UI_DEV").ok().flatten().unwrap_or_default() == "1";
        }
    }
    false
}

fn read_last_request_id() -> String {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("DEV_LAST_REQUEST_ID").ok().flatten())
        .unwrap_or_default()
}

fn read_last_curl() -> String {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("DEV_LAST_CURL").ok().flatten())
        .unwrap_or_default()
}

async fn copy_to_clipboard(text: String) {
    if let Some(win) = web_sys::window() {
        let nav = win.navigator();
        // Intentar clipboard API nativa (web_sys::Navigator::clipboard() retorna Clipboard)
        let clipboard = nav.clipboard();
        let write = clipboard.write_text(&text);
        if wasm_bindgen_futures::JsFuture::from(write).await.is_ok() {
            return;
        }
        // Fallback simple
        let _ = win.alert_with_message(&format!("cURL copiado (fallback): {}", &text));
    }
}

#[component]
pub fn DevBanner() -> Element {
    if !ui_dev_enabled() {
        return rsx!(div {});
    }
    let last_id = use_signal(read_last_request_id);
    let last_curl = use_signal(read_last_curl);

    // Polling simple para dev: refrescar cada 1s
    use_effect(move || {
        let mut s1 = last_id;
        let mut s2 = last_curl;
        s1.set(read_last_request_id());
        s2.set(read_last_curl());
    });

    rsx! {
        div { class: "dev-banner",
            style: "position:fixed;bottom:0;left:0;right:0;background:#111;color:#eee;padding:8px 12px;font-family:monospace;z-index:9999;display:flex;gap:12px;align-items:center;",
            span { "X-Request-Id: " }
            code { style: "max-width:50vw;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;", "{last_id()}" }
            button { 
                onclick: move |_| {
                    let curl = last_curl();
                    wasm_bindgen_futures::spawn_local(copy_to_clipboard(curl));
                },
                style: "margin-left:auto;background:#444;color:#fff;border:none;padding:6px 10px;border-radius:4px;cursor:pointer;",
                "Copiar cURL"
            }
        }
    }
}


