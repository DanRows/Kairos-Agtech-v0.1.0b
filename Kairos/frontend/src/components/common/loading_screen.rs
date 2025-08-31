// ================================
// Kairos Frontend - Loading Screen Component
// Componente de pantalla de carga con assets optimizados
// ===============================

use dioxus::prelude::*;
use crate::assets::*;

#[component]
pub fn LoadingScreen(
    #[props(optional)] message: Option<String>,
    #[props(optional)] show_progress: Option<bool>
) -> Element {
    let message = message.unwrap_or("Cargando Kairos...".to_string());
    let show_progress = show_progress.unwrap_or(true);

    rsx! {
        div {
            id: "loading-screen",
            class: "loading-screen",
            role: "status",
            "aria-live": "polite",
            "aria-label": "Cargando aplicación",

            div {
                class: "loading-container",
                // Skip link para accesibilidad
                a {
                    href: "#main",
                    class: "skip-link",
                    "Saltar al contenido principal"
                }

                // Logo
                div {
                    class: "loading-logo-wrapper",
                    img {
                        src: "{LOGO_SVG}",
                        alt: "Kairos",
                        class: "loading-logo",
                        "aria-hidden": "true"
                    }
                }

                // Texto principal
                div {
                    class: "loading-text-container",
                    h1 {
                        class: "loading-brand",
                        "Kairos"
                    }
                    p {
                        class: "loading-subtitle",
                        "🌱 Logística Predictiva para el Agro"
                    }
                    p {
                        class: "loading-description",
                        id: "loading-message",
                        "{message}"
                    }
                }

                // Barra de progreso condicional
                {
                    if show_progress {
                        Some(rsx!(div {
                            class: "loading-progress",
                            div {
                                class: "loading-progress-fill",
                                id: "loading-bar",
                                "aria-valuemin": "0",
                                "aria-valuemax": "100",
                                "aria-valuenow": "50",
                                role: "progressbar",
                                "aria-labelledby": "loading-message"
                            }
                        }))
                    } else {
                        None
                    }
                }

                // Indicador de estado
                div {
                    class: "loading-status",
                    div {
                        class: "loading-spinner",
                        "aria-hidden": "true"
                    }
                    span {
                        id: "loading-status-text",
                        "Inicializando..."
                    }
                }
            }
        }
    }
}
