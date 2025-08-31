//! Estilos CSS para menús contextuales
//!
//! Este módulo importa los estilos CSS necesarios para el funcionamiento
//! correcto de los menús contextuales.

// Función para inyectar los estilos CSS de menús contextuales
#[cfg(target_arch = "wasm32")]
pub fn inject_contextual_menu_styles() {
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            // Solo inyectar si no existe ya
            if doc.get_element_by_id("contextual-menu-styles").is_none() {
                const CONTEXTUAL_MENU_CSS: &str = include_str!("../../../public/styles/contextual_menu.css");
                if let Ok(style) = doc.create_element("style") {
                    let _ = style.set_attribute("id", "contextual-menu-styles");
                    style.set_text_content(Some(CONTEXTUAL_MENU_CSS));
                    if let Some(head) = doc.head() {
                        let _ = head.append_child(&style);
                    } else if let Some(body) = doc.body() {
                        let _ = body.append_child(&style);
                    }
                }
            }
        }
    }
}

// Para compilación en otros targets, no hacer nada
#[cfg(not(target_arch = "wasm32"))]
pub fn inject_contextual_menu_styles() {}
