//! Sistema de menús contextuales reutilizable
//!
//! Este componente proporciona menús desplegables contextuales
//! con opciones personalizables para mejorar la UX.

// Importar función de estilos CSS
use crate::components::common::contextual_menu_css::inject_contextual_menu_styles;

use dioxus::prelude::*;
use crate::Route;

/// Item de menú para el menú contextual
#[derive(Clone, PartialEq)]
pub struct MenuItem {
    pub label: String,
    pub icon: Option<String>,
    pub action: Callback<()>,
    pub disabled: bool,
    pub danger: bool,
    pub shortcut: Option<String>,
}

/// Separador de menú
#[derive(Clone, PartialEq)]
pub struct MenuSeparator;

/// Props para el menú contextual
#[derive(Props, Clone, PartialEq)]
pub struct ContextualMenuProps {
    pub items: Vec<MenuItem>,
    pub separators: Vec<usize>, // índices donde colocar separadores
    pub position: Option<MenuPosition>,
    pub trigger: Element,
}

/// Posición del menú contextual
#[derive(Clone, PartialEq, Debug)]
pub enum MenuPosition {
    BottomLeft,
    BottomRight,
    TopLeft,
    TopRight,
}

/// Componente de menú contextual reutilizable
#[component]
pub fn ContextualMenu(props: ContextualMenuProps) -> Element {
    let mut is_open = use_signal(|| false);

    let position_class = match props.position.unwrap_or(MenuPosition::BottomRight) {
        MenuPosition::BottomLeft => "menu-bottom-left",
        MenuPosition::BottomRight => "menu-bottom-right",
        MenuPosition::TopLeft => "menu-top-left",
        MenuPosition::TopRight => "menu-top-right",
    };

    // Clonamos los items para evitar problemas de lifetime
    let items = props.items.clone();
    let separators = props.separators.clone();

    rsx! {
        div {
            class: "contextual-menu-container",
            // Evento global para cerrar menú al hacer click fuera
            onclick: move |_| is_open.set(false),

            // Trigger del menú
            div {
                class: "menu-trigger",
                onclick: move |event| {
                    // Evitar que el evento se propague al contenedor
                    event.stop_propagation();
                    is_open.set(!is_open());
                },
                {props.trigger}
            }

            // Menú desplegable
            if is_open() {
                div {
                    class: "contextual-menu {position_class}",
                    onclick: move |event| {
                        // Evitar que el evento se propague al contenedor
                        event.stop_propagation();
                    },
                    for (index, item) in items.iter().enumerate() {
                        // Separador si corresponde
                        if separators.contains(&index) {
                            div { class: "menu-separator" }
                        }

                        // Item del menú
                        {
                            let item_clone = item.clone();
                            let mut is_open_clone = is_open.clone();
                            rsx! {
                                div {
                                    class: {
                                        let mut classes = "menu-item".to_string();
                                        if item.disabled {
                                            classes.push_str(" disabled");
                                        }
                                        if item.danger {
                                            classes.push_str(" danger");
                                        }
                                        classes
                                    },
                                    onclick: move |_| {
                                        if !item_clone.disabled {
                                            item_clone.action.call(());
                                            is_open_clone.set(false);
                                        }
                                    },
                                    if let Some(icon) = &item.icon {
                                        span { class: "menu-icon", "{icon}" }
                                    }
                                    span { class: "menu-label", "{item.label}" }
                                    if let Some(shortcut) = &item.shortcut {
                                        span { class: "menu-shortcut", "{shortcut}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Hook para crear menús contextuales fácilmente
pub fn use_contextual_menu() -> ContextualMenuBuilder {
    ContextualMenuBuilder {
        items: Vec::new(),
        separators: Vec::new(),
        position: MenuPosition::BottomRight,
    }
}

/// Builder para crear menús contextuales
pub struct ContextualMenuBuilder {
    pub items: Vec<MenuItem>,
    pub separators: Vec<usize>,
    pub position: MenuPosition,
}

impl ContextualMenuBuilder {
    /// Agregar un item al menú
    pub fn item(mut self, label: impl Into<String>, icon: Option<String>, action: Callback<()>) -> Self {
        self.items.push(MenuItem {
            label: label.into(),
            icon,
            action,
            disabled: false,
            danger: false,
            shortcut: None,
        });
        self
    }

    /// Agregar un item deshabilitado
    pub fn disabled_item(mut self, label: impl Into<String>, icon: Option<String>) -> Self {
        self.items.push(MenuItem {
            label: label.into(),
            icon,
            action: Callback::new(|_| {}),
            disabled: true,
            danger: false,
            shortcut: None,
        });
        self
    }

    /// Agregar un item peligroso (rojo)
    pub fn danger_item(mut self, label: impl Into<String>, icon: Option<String>, action: Callback<()>) -> Self {
        self.items.push(MenuItem {
            label: label.into(),
            icon,
            action,
            disabled: false,
            danger: true,
            shortcut: None,
        });
        self
    }

    /// Agregar un separador después del último item
    pub fn separator(mut self) -> Self {
        self.separators.push(self.items.len());
        self
    }

    /// Establecer la posición del menú
    pub fn position(mut self, position: MenuPosition) -> Self {
        self.position = position;
        self
    }

    /// Construir el menú contextual
    pub fn build(self, trigger: Element) -> Element {
        rsx! {
            ContextualMenu {
                items: self.items,
                separators: self.separators,
                position: Some(self.position),
                trigger: trigger,
            }
        }
    }
}




/// Menú contextual principal para dashboards - UNE TODAS LAS OPCIONES
#[component]
pub fn MainContextualMenu() -> Element {
    // Inyectar estilos CSS al montar el componente
    use_effect(|| {
        inject_contextual_menu_styles();
    });

    let lang = crate::hooks::use_i18n::use_i18n();
    let wallet_info = crate::components::common::wallet_status::use_wallet_status();
    let mut show_wallet_modal = use_signal(|| false);

    // Crear menú con todas las opciones organizadas por secciones
    let menu_builder = use_contextual_menu()
        .position(MenuPosition::TopRight) // Se despliega HACIA ABAJO del botón
        // ===== BLOQUECHAIN =====
        .item(
            "🔗 Blockchain",
            None,
            Callback::new(move |_| {
                use_navigator().push(Route::BlockchainWalletPage {});
            })
        )
        .item(
            "   Conectar Wallet",
            Some("🔗".to_string()),
            Callback::new(move |_| {
                show_wallet_modal.set(true);
            })
        )
        .item(
            "   NFTs",
            Some("🎨".to_string()),
            Callback::new(move |_| {
                use_navigator().push(Route::BlockchainNftsPage {});
            })
        )
        .item(
            "   Transacciones",
            Some("💰".to_string()),
            Callback::new(move |_| {
                use_navigator().push(Route::BlockchainTransactionsPage {});
            })
        )
        .item(
            "   Estado de Red",
            Some("🌐".to_string()),
            Callback::new(move |_| {
                use_navigator().push(Route::BlockchainAdminPage {});
            })
        )
        .separator()
        // ===== WALLET INFO =====
        .item(
            if wallet_info().is_connected {
                format!("💰 Balance: {}", wallet_info().balance)
            } else {
                "💰 Wallet Desconectada".to_string()
            },
            None,
            Callback::new(move |_| {
                // Mostrar información completa de wallet
                if let Some(address) = &wallet_info().address {
                    let address_display = if address.len() > 20 {
                        format!("{}...{}", &address[..10], &address[address.len()-6..])
                    } else {
                        address.clone()
                    };

                    crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                        kind: crate::components::common::ToastKind::Info,
                        message: format!("Dirección: {}\nBalance: {}\nÚltima actualización: {}", address_display, wallet_info().balance, wallet_info().last_updated.format("%H:%M:%S")),
                    });
                } else {
                    crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                        kind: crate::components::common::ToastKind::Info,
                        message: "Wallet no conectada. Haz click en 'Conectar Wallet' para conectar.".to_string(),
                    });
                }
            })
        )
        .item(
            "📋 Copiar Dirección",
            None,
            Callback::new(move |_| {
                if let Some(address) = &wallet_info().address {
                    // Mostrar la dirección completa en un toast (clipboard API puede ser problemático)
                    crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                        kind: crate::components::common::ToastKind::Info,
                        message: format!("Dirección completa: {}", address),
                    });
                } else {
                    crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                        kind: crate::components::common::ToastKind::Info,
                        message: "No hay wallet conectada para mostrar dirección".to_string(),
                    });
                }
            })
        )
        .separator()
        // ===== REPORTES Y DASHBOARDS =====
        .item(
            "📊 Reportes",
            None,
            Callback::new(move |_| {
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: "Sistema de reportes próximamente disponible".to_string(),
                });
            })
        )
        .item(
            "   Dashboard Productor",
            Some("🌱".to_string()),
            Callback::new(move |_| {
                use_navigator().push(Route::DashboardProducerPage {});
            })
        )
        .item(
            "   Dashboard Consumidor",
            Some("🛒".to_string()),
            Callback::new(move |_| {
                use_navigator().push(Route::DashboardConsumerPage {});
            })
        )
        .item(
            "   Dashboard Transportista",
            Some("🚚".to_string()),
            Callback::new(move |_| {
                use_navigator().push(Route::DashboardTransporterPage {});
            })
        )
        .item(
            "   Dashboard Admin",
            Some("⚙️".to_string()),
            Callback::new(move |_| {
                use_navigator().push(Route::DashboardAdminPage {});
            })
        )
        .separator()
        // ===== CONFIGURACIÓN =====
        .item(
            "⚙️ Configuración",
            None,
            Callback::new(move |_| {
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: "Panel de configuración próximamente disponible".to_string(),
                });
            })
        )
        .item(
            "   👤 Perfil de Usuario",
            None,
            Callback::new(move |_| {
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: "Gestión de perfil próximamente disponible".to_string(),
                });
            })
        )
        .item(
            "   🎨 Tema Oscuro/Claro",
            None,
            Callback::new(move |_| {
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: "Cambio de tema próximamente disponible".to_string(),
                });
            })
        )
        .item(
            "   🌐 Idioma",
            None,
            Callback::new(move |_| {
                let current_lang = get_translation_from_signal(&lang, "language.current");
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: format!("Idioma actual: {}", current_lang),
                });
            })
        )
        .separator()
        // ===== HERRAMIENTAS =====
        .item(
            "🔧 Herramientas",
            None,
            Callback::new(move |_| {
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: "Herramientas avanzadas próximamente disponible".to_string(),
                });
            })
        )
        .item(
            "   📊 Analytics",
            None,
            Callback::new(move |_| {
                use_navigator().push(Route::BlockchainAdminPage {});
            })
        )
        .item(
            "   🔍 Buscador",
            None,
            Callback::new(move |_| {
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: "Buscador global próximamente disponible".to_string(),
                });
            })
        )
        .item(
            "   📋 Historial",
            None,
            Callback::new(move |_| {
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: "Historial de actividades próximamente disponible".to_string(),
                });
            })
        )
        .separator()
        // ===== AYUDA =====
        .item(
            "❓ Ayuda",
            None,
            Callback::new(move |_| {
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: "📚 Centro de Ayuda Kairos\n\n• 🌱 Para productores: Gestiona tus lotes y cosechas\n• 🛒 Para consumidores: Compra productos verificados\n• 🚚 Para transportistas: Gestiona envíos y logística\n• ⚙️ Para admins: Configuración del sistema".to_string(),
                });
            })
        )
        .item(
            "   📖 Documentación",
            None,
            Callback::new(move |_| {
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: "📖 Documentación en desarrollo".to_string(),
                });
            })
        )
        .item(
            "   💬 Soporte",
            None,
            Callback::new(move |_| {
                crate::components::common::use_toaster().push.call(crate::components::common::toaster::Toast {
                    kind: crate::components::common::ToastKind::Info,
                    message: "💬 Contacta con soporte: support@kairos.com".to_string(),
                });
            })
        )
        .separator()
        // ===== ACCIONES =====
        .item(
            "🔄 Actualizar Página",
            None,
            Callback::new(move |_| {
                if let Some(window) = web_sys::window() {
                    let _ = window.location().reload();
                }
            })
        )
        .item(
            "📱 Estado del Sistema",
            None,
            Callback::new(move |_| {
                use_navigator().push(Route::DebugStatusPage {});
            })
        )
        .separator()
        // ===== SALIR =====
        .danger_item(
            "🚪 Cerrar Sesión",
            None,
            Callback::new(move |_| {
                // Usar la función de logout mejorada
                crate::services::auth::logout_direct();
            })
        );

    let trigger = rsx! {
        button {
            class: "btn btn-outline btn-sm main-menu-trigger",
            title: "Menú Principal - Click para ver todas las opciones",
            "⋮⋮⋮"
        }
    };

    rsx! {
        {menu_builder.build(trigger)},
        // Modal de wallet (funcionalidad completa)
        if show_wallet_modal() {
            crate::components::common::Modal {
                open: show_wallet_modal(),
                on_close: move |_| show_wallet_modal.set(false),
                title: get_translation_from_signal(&lang, "blockchain.wallet"),
                div { class: "p-6",
                    crate::components::blockchain::WalletConnection {}
                }
            }
        }
    }
}

fn get_translation_from_signal(lang: &Signal<kairos_common::Language>, key: &str) -> String {
    use kairos_common::Language;
    let language = match lang() {
        Language::Spanish => Language::Spanish,
        Language::English => Language::English,
        Language::Portuguese => Language::Portuguese,
        Language::French => Language::French,
        Language::German => Language::German,
        Language::Italian => Language::Italian,
        Language::Russian => Language::Russian,
        Language::Chinese => Language::Chinese,
        Language::Japanese => Language::Japanese,
        Language::Korean => Language::Korean,
    };
    crate::i18n::translations::get_translation(language, key)
}

