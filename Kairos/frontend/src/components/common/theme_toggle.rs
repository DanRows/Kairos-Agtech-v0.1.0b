use dioxus::prelude::*;

fn get_initial_theme() -> String {
    if let Some(win) = web_sys::window() {
        if let Some(storage) = win.local_storage().ok().flatten() {
            if let Some(s) = storage.get_item("THEME").ok().flatten() {
                return s;
            }
        }
        if let Some(doc) = win.document() {
            if let Some(el) = doc.document_element() {
                if let Some(v) = el.get_attribute("data-theme") {
                    return v;
                }
            }
        }
    }
    "light".to_string()
}

fn apply_theme(theme: &str) {
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Some(el) = doc.document_element() {
                let _ = el.set_attribute("data-theme", theme);
            }
        }
        if let Some(storage) = win.local_storage().ok().flatten() {
            let _ = storage.set_item("THEME", theme);
        }
    }
}

#[component]
pub fn ThemeToggle() -> Element {
    let mut theme = use_signal(get_initial_theme);

    // Aplicar el tema inicial una sola vez al montar
    use_effect(move || {
        let initial_theme = get_initial_theme();
        apply_theme(&initial_theme);
        theme.set(initial_theme.clone());
    });

    rsx! {
        button {
            class: "theme-toggle",
            onclick: move |_| {
                let current = theme();
                let next = if current == "dark" {
                    "light".to_string()
                } else {
                    "dark".to_string()
                };

                theme.set(next.clone());
                apply_theme(&next);
            },
            "aria-label": if theme() == "dark" { "Cambiar a modo claro" } else { "Cambiar a modo oscuro" },
            r#type: "button",
            {
                if theme() == "dark" {
                    Some(rsx!(svg {
                        class: "theme-icon",
                        width: "20",
                        height: "20",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        view_box: "0 0 24 24",
                        path { d: "M12 2v2" }
                        path { d: "M12 20v2" }
                        path { d: "M4.93 4.93l1.41 1.41" }
                        path { d: "M17.66 17.66l1.41 1.41" }
                        path { d: "M2 12h2" }
                        path { d: "M20 12h2" }
                        path { d: "M6.34 6.34L4.93 4.93" }
                        path { d: "M19.07 19.07l-1.41-1.41" }
                    }))
                } else {
                    Some(rsx!(svg {
                        class: "theme-icon",
                        width: "20",
                        height: "20",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        view_box: "0 0 24 24",
                        path { d: "M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" }
                    }))
                }
            }
        }
    }
}


