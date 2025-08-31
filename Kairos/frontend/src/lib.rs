// Declaración explícita de módulos
pub mod components;
pub mod pages;
pub mod hooks;
pub mod i18n;
pub mod services;
pub mod utils;
pub mod types;
pub mod assets;

use dioxus::prelude::*;
use dioxus_router::{Routable, Router};
use crate::components::common::{LanguageSelector, ThemeToggle, Toaster, DevBanner, BlockchainNotificationSystem, ProtectedDashboard, ProtectedRoute};
use crate::components::pages::*;
use crate::pages::{BlockchainProducerPage, BlockchainConsumerPage, BlockchainTransporterPage, BlockchainAdminPage, BlockchainWalletPage, BlockchainNftsPage, BlockchainTransactionsPage, BlockchainCreateNftPage, ShipmentsPage};

use crate::assets::*;
use chrono::Datelike;

#[cfg(target_arch = "wasm32")]
fn inject_global_styles() {
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            // En debug, usar CSS embebido para hot reload
            #[cfg(debug_assertions)]
            {
                if doc.get_element_by_id("kairos-global-style").is_none() {
                    const GLOBAL_CSS: &str = include_str!("../public/styles.css");
                    if let Ok(style) = doc.create_element("style") {
                        let _ = style.set_attribute("id", "kairos-global-style");
                        style.set_text_content(Some(GLOBAL_CSS));
                        if let Some(head) = doc.head() {
                            let _ = head.append_child(&style);
                        } else if let Some(body) = doc.body() {
                            let _ = body.append_child(&style);
                        }
                    }
                }
            }
            // En producción, usar link externo
            #[cfg(not(debug_assertions))]
            {
                if doc.get_element_by_id("kairos-global-css").is_none() {
                    if let Ok(link) = doc.create_element("link") {
                        let _ = link.set_attribute("id", "kairos-global-css");
                        let _ = link.set_attribute("rel", "stylesheet");
                        let _ = link.set_attribute("href", "/styles.css");
                        if let Some(head) = doc.head() {
                            let _ = head.append_child(&link);
                        } else if let Some(body) = doc.body() {
                            let _ = body.append_child(&link);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn inject_global_styles() {}

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[route("/")]
    Index {},
    #[route("/login")]
    LoginPage {},
    #[route("/register")]
    RegisterPage {},
    #[route("/dashboard/producer")]
    DashboardProducerPage {},
    #[route("/dashboard/consumer")]
    DashboardConsumerPage {},
    #[route("/dashboard/transporter")]
    DashboardTransporterPage {},
    #[route("/dashboard/admin")]
    DashboardAdminPage {},
    #[route("/debug/status")]
    DebugStatusPage {},
    #[route("/access-denied")]
    AccessDeniedPage {},
    #[route("/verify-email")]
    VerifyEmailPage {},
    #[route("/reset-password")]
    ResetPasswordPage {},

    #[route("/blockchain/producer")]
    BlockchainProducerPage {},
    #[route("/blockchain/consumer")]
    BlockchainConsumerPage {},
    #[route("/blockchain/transporter")]
    BlockchainTransporterPage {},
    #[route("/blockchain/admin")]
    BlockchainAdminPage {},
    #[route("/blockchain/wallet")]
    BlockchainWalletPage {},
    #[route("/blockchain/nfts")]
    BlockchainNftsPage {},
    #[route("/blockchain/transactions")]
    BlockchainTransactionsPage {},
    #[route("/blockchain/create-nft")]
    BlockchainCreateNftPage {},

    #[route("/shipments")]
    ShipmentsPage {},
}

// Implementación de las rutas con protección RBAC usando el sistema estándar de Dioxus Router
impl Route {
    pub fn render(&self) -> Element {
        match self {
            // Rutas públicas
            Route::Index {} => rsx! {
                Index {}
            },
            Route::LoginPage {} => rsx! {
                LoginPage {}
            },
            Route::RegisterPage {} => rsx! {
                RegisterPage {}
            },
            Route::VerifyEmailPage {} => rsx! {
                VerifyEmailPage {}
            },
            Route::ResetPasswordPage {} => rsx! {
                ResetPasswordPage {}
            },
            Route::AccessDeniedPage {} => rsx! {
                AccessDeniedPage {}
            },

            // Dashboard del Productor - Solo para productores
            Route::DashboardProducerPage {} => rsx! {
                ProtectedDashboard {
                    allowed_role: "producer".to_string(),
                    DashboardProducerPage {}
                }
            },

            // Dashboard del Consumidor - Solo para consumidores
            Route::DashboardConsumerPage {} => rsx! {
                ProtectedDashboard {
                    allowed_role: "consumer".to_string(),
                    DashboardConsumerPage {}
                }
            },

            // Dashboard del Transportista - Solo para transportistas
            Route::DashboardTransporterPage {} => rsx! {
                ProtectedDashboard {
                    allowed_role: "transporter".to_string(),
                    DashboardTransporterPage {}
                }
            },

            // Dashboard del Admin - Solo para administradores
            Route::DashboardAdminPage {} => rsx! {
                ProtectedDashboard {
                    allowed_role: "admin".to_string(),
                    DashboardAdminPage {}
                }
            },

            // Rutas de Blockchain - Requieren autenticación pero no rol específico
            Route::BlockchainProducerPage {} => rsx! {
                ProtectedRoute {
                    required_roles: None,
                    BlockchainProducerPage {}
                }
            },
            Route::BlockchainConsumerPage {} => rsx! {
                ProtectedRoute {
                    required_roles: None,
                    BlockchainConsumerPage {}
                }
            },
            Route::BlockchainTransporterPage {} => rsx! {
                ProtectedRoute {
                    required_roles: None,
                    BlockchainTransporterPage {}
                }
            },
            Route::BlockchainAdminPage {} => rsx! {
                ProtectedRoute {
                    required_roles: None,
                    BlockchainAdminPage {}
                }
            },
            Route::BlockchainWalletPage {} => rsx! {
                ProtectedRoute {
                    required_roles: None,
                    BlockchainWalletPage {}
                }
            },
            Route::BlockchainNftsPage {} => rsx! {
                ProtectedRoute {
                    required_roles: None,
                    BlockchainNftsPage {}
                }
            },
            Route::BlockchainTransactionsPage {} => rsx! {
                ProtectedRoute {
                    required_roles: None,
                    BlockchainTransactionsPage {}
                }
            },
            Route::BlockchainCreateNftPage {} => rsx! {
                ProtectedRoute {
                    required_roles: None,
                    BlockchainCreateNftPage {}
                }
            },

            // Página de envíos - Requiere autenticación
            Route::ShipmentsPage {} => rsx! {
                ProtectedRoute {
                    required_roles: None,
                    ShipmentsPage {}
                }
            },

            // Debug - Solo para administradores
            Route::DebugStatusPage {} => rsx! {
                ProtectedDashboard {
                    allowed_role: "admin".to_string(),
                    DebugStatusPage {}
                }
            }
        }
    }
}

pub fn app() -> Element {
    inject_global_styles();
    
    // Establecer el título del documento directamente
    use_effect(move || {
        // Establecer el título inmediatamente
        if let Some(window) = web_sys::window() {
            if let Some(document) = window.document() {
                let _ = document.set_title("Kairos Agtech 🌱 - Logística Predictiva para el Agro");
            }
        }
    });
    
    rsx! {
        Toaster {
            BlockchainNotificationSystem {
                div { class: "app",
                    header { class: "app-header",
                        nav { class: "navbar",
                            a { href: "/", class: "brand",
                                img {
                                    src: "{LOGO_SVG}",
                                    alt: "Kairos Logo",
                                    class: "logo"
                                }
                            }
                            div { class: "nav-links",
                                ThemeToggle {}
                                LanguageSelector {}
                            }
                        }
                    }
                    main { class: "app-content",
                        Router::<Route> {}
                    }
                    footer { class: "app-footer", "© Kairos {chrono::Utc::now().year()}" }
                    DevBanner {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::*;

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn test_app_renders() {
        let _app = app();
    }
}