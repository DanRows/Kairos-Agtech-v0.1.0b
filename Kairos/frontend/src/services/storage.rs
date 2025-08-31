use web_sys::window;

// Flash messages stored in localStorage to survive navigation
pub fn set_flash(kind: &str, message: &str) {
    if let Some(win) = window() {
        if let Ok(Some(storage)) = win.local_storage() {
            let _ = storage.set_item("flash_kind", kind);
            let _ = storage.set_item("flash_message", message);
        }
    }
}

pub fn take_flash() -> Option<(String, String)> {
    if let Some(win) = window() {
        if let Ok(Some(storage)) = win.local_storage() {
            let kind = storage.get_item("flash_kind").ok().flatten();
            let msg = storage.get_item("flash_message").ok().flatten();
            if let (Some(k), Some(m)) = (kind, msg) {
                let _ = storage.remove_item("flash_kind");
                let _ = storage.remove_item("flash_message");
                return Some((k, m));
            }
        }
    }
    None
}
