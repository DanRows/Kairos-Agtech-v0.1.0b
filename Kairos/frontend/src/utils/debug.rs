use web_sys::window;

/// Verifica si el debug HTTP está habilitado
pub fn should_debug_http() -> bool {
    window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("DEBUG_HTTP").ok().flatten())
        .unwrap_or_default() == "1"
}

/// Verifica si el debug de UI está habilitado
pub fn should_debug_ui() -> bool {
    window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("UI_DEV").ok().flatten())
        .unwrap_or_default() == "1"
}

/// Verifica si el modo de desarrollo está habilitado
pub fn is_dev_mode() -> bool {
    cfg!(debug_assertions) || should_debug_ui()
}

/// Log de debug categorizados
pub fn log_debug(category: &str, message: &str) {
    if should_debug_ui() {
        web_sys::console::log_1(&format!("[{}] {}", category, message).into());
    }
}

/// Log de debug HTTP específico
pub fn log_http(method: &str, url: &str, status: Option<u16>) {
    if should_debug_http() {
        let status_str = status.map_or(String::new(), |s| format!(" -> {}", s));
        web_sys::console::log_1(&format!("HTTP {} {}{}", method, url, status_str).into());
    }
}

/// Log de errores (siempre se muestran)
pub fn log_error(category: &str, message: &str) {
    web_sys::console::error_1(&format!("[{}] {}", category, message).into());
}

/// Log de advertencias (siempre se muestran)
pub fn log_warn(category: &str, message: &str) {
    web_sys::console::warn_1(&format!("[{}] {}", category, message).into());
}

/// Log de información (solo en dev mode)
pub fn log_info(category: &str, message: &str) {
    if is_dev_mode() {
        web_sys::console::info_1(&format!("[{}] {}", category, message).into());
    }
}

/// Guarda información de debugging en localStorage
pub fn save_debug_info(key: &str, value: &str) {
    if should_debug_ui() {
        if let Some(win) = window() {
            if let Ok(Some(storage)) = win.local_storage() {
                let _ = storage.set_item(&format!("DEV_{}", key), value);
            }
        }
    }
}

/// Obtiene información de debugging de localStorage
pub fn get_debug_info(key: &str) -> Option<String> {
    if should_debug_ui() {
        window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(&format!("DEV_{}", key)).ok().flatten())
    } else {
        None
    }
}

/// Construye un comando cURL aproximado para debug
pub fn build_debug_curl(method: &str, url: &str, body: Option<&serde_json::Value>) -> String {
    let mut curl = format!("curl -i -X {} '{}'", method, url);
    curl.push_str(" -H 'Content-Type: application/json'");
    
    if let Some(json) = body {
        curl.push_str(&format!(" -d '{}'", json));
    }
    
    curl
}

/// Macros para logging más convenientes
#[macro_export]
macro_rules! debug_log {
    ($category:expr, $($arg:tt)*) => {
        $crate::utils::debug::log_debug($category, &format!($($arg)*))
    };
}

#[macro_export]
macro_rules! error_log {
    ($category:expr, $($arg:tt)*) => {
        $crate::utils::debug::log_error($category, &format!($($arg)*))
    };
}

#[macro_export]
macro_rules! warn_log {
    ($category:expr, $($arg:tt)*) => {
        $crate::utils::debug::log_warn($category, &format!($($arg)*))
    };
}

#[macro_export]
macro_rules! info_log {
    ($category:expr, $($arg:tt)*) => {
        $crate::utils::debug::log_info($category, &format!($($arg)*))
    };
}
