use dioxus::prelude::*;
use wasm_bindgen_futures::spawn_local;
use gloo_timers;
use crate::components::common::{NotificationBanner, NotificationKind};

/// Hook reutilizable para manejar flash messages
/// Elimina la duplicación de código en todas las páginas de dashboard
#[derive(Clone)]
pub struct FlashMessage {
    pub kind: NotificationKind,
    pub message: String,
}

impl FlashMessage {
    pub fn success(message: impl Into<String>) -> Self {
        Self {
            kind: NotificationKind::Success,
            message: message.into(),
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            kind: NotificationKind::Error,
            message: message.into(),
        }
    }
}

/// Hook que maneja flash messages automáticamente
/// 
/// # Uso:
/// ```rust
/// let flash_banner = use_flash_message();
/// 
/// rsx! {
///     {flash_banner}
///     // ... resto del contenido
/// }
/// ```
pub fn use_flash_message() -> Element {
    let mut flash = use_signal(|| {
        crate::services::take_flash().map(|(kind, msg)| {
            FlashMessage {
                kind: if kind == "success" { 
                    NotificationKind::Success 
                } else { 
                    NotificationKind::Error 
                },
                message: msg,
            }
        })
    });

    // Auto-hide después de 5 segundos
    use_effect(move || {
        if flash().is_some() {
            let mut flash = flash;
            spawn_local(async move {
                gloo_timers::future::sleep(std::time::Duration::from_millis(5000)).await;
                flash.set(None);
            });
        }
    });

    if let Some(flash_msg) = flash() {
        rsx! {
            NotificationBanner { 
                kind: flash_msg.kind.clone(), 
                message: flash_msg.message.clone(), 
                on_close: move |_| flash.set(None) 
            }
        }
    } else {
        rsx! { div {} }
    }
}





