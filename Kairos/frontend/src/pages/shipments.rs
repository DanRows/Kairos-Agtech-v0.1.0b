use dioxus::prelude::*;
use crate::components::common::Card;

#[component]
pub fn ShipmentsPage() -> Element {
    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-4",
                h2 { class: "text-xl font-bold", "Envíos y Transportes" }
            }

            div { class: "grid grid-3",
                Card { title: Some("Envíos Activos".to_string()), subtitle: Some("Estado actual".to_string()),
                    div { class: "card-body",
                        p { class: "text-sm text-gray-500", "Sistema de envíos próximamente disponible" }
                    }
                }
                Card { title: Some("Historial".to_string()), subtitle: Some("Envíos completados".to_string()),
                    div { class: "card-body",
                        p { class: "text-sm text-gray-500", "Historial de envíos próximamente disponible" }
                    }
                }
                Card { title: Some("Nuevo Envío".to_string()), subtitle: Some("Crear envío".to_string()),
                    div { class: "card-body",
                        p { class: "text-sm text-gray-500", "Creación de envíos próximamente disponible" }
                    }
                }
            }
        }
    }
}
