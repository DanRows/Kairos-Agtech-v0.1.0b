use dioxus::prelude::*;
use crate::components::common::{Card, MainContextualMenu};

#[component]
pub fn DashboardAdmin() -> Element {
    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-4",
                h2 { class: "text-xl font-bold", "Dashboard Admin" }
                div { class: "flex gap-3",
                    // Botones principales de acción
                    a { href: "/configs", class: "btn btn-primary", "Configs" }
                    a { href: "/logs", class: "btn btn-secondary", "Logs" }

                    // Menú contextual principal con todas las opciones
                    MainContextualMenu {}
                }
            }
            div { class: "grid grid-3",
                Card { title: Some("Estado del sistema".to_string()), subtitle: Some("Visión general".to_string()),
                    div { class: "card-body",
                        p { class: "text-sm text-gray-500", "Métricas y health checks (próximamente)" }
                    }
                }
                Card { title: Some("Configuraciones".to_string()), subtitle: Some("Gestión".to_string()),
                    div { class: "card-body",
                        a { href: "/configs", class: "btn btn-link", "Ir a Configs" }
                    }
                }
                Card { title: Some("Auditoría".to_string()), subtitle: Some("Logs y eventos".to_string()),
                    div { class: "card-body",
                        a { href: "/logs", class: "btn btn-link", "Ver Logs" }
                    }
                }
            }
        }
    }
}


