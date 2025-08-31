use dioxus::prelude::*;
use crate::Route;

/// Item de breadcrumb
#[derive(Clone, PartialEq)]
pub struct BreadcrumbItem {
    /// Texto a mostrar
    pub label: String,
    /// Ruta a la que navega (opcional, si es None no es clickeable)
    pub route: Option<Route>,
    /// Si está activo (último item)
    pub active: bool,
    /// Icono opcional
    pub icon: Option<String>,
}

/// Props para el componente BreadcrumbNavigation
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbNavigationProps {
    /// Items del breadcrumb
    pub items: Vec<BreadcrumbItem>,
    /// Separador entre items
    #[props(optional)]
    pub separator: Option<String>,
    /// Clase CSS adicional
    #[props(optional)]
    pub class: Option<String>,
    /// Si mostrar íconos
    #[props(optional)]
    pub show_icons: Option<bool>,
}

/// Componente principal BreadcrumbNavigation
#[component]
pub fn BreadcrumbNavigation(props: BreadcrumbNavigationProps) -> Element {
    let separator = props.separator.unwrap_or_else(|| "/".to_string());
    let show_icons = props.show_icons.unwrap_or(true);
    let base_class = props.class.unwrap_or_else(|| "breadcrumb-navigation".to_string());

    rsx! {
        nav {
            class: "{base_class}",
            "aria-label": "Breadcrumb",

            ol {
                class: "flex items-center space-x-2 text-sm text-gray-500",

                for (index, item) in props.items.iter().enumerate() {
                    // Item del breadcrumb
                    li {
                        class: "flex items-center",
                        key: "breadcrumb-{index}",

                        // Icono si existe y está habilitado
                        if show_icons && item.icon.is_some() {
                            span {
                                class: "mr-2 text-gray-400",
                                "{item.icon.as_ref().unwrap()}"
                            }
                        }

                        // Link clickeable o texto
                        if let Some(route) = &item.route {
                            if !item.active {
                                // Link clickeable
                                dioxus_router::Link {
                                    to: route.clone(),
                                    class: "hover:text-blue-600 transition-colors cursor-pointer",
                                    "{item.label}"
                                }
                            } else {
                                // Item activo (último)
                                span {
                                    class: "text-gray-900 font-medium",
                                    "aria-current": "page",
                                    "{item.label}"
                                }
                            }
                        } else {
                            // Texto no clickeable
                            span {
                                class: if item.active { "text-gray-900 font-medium" } else { "text-gray-500" },
                                "{item.label}"
                            }
                        }
                    }

                    // Separador (excepto para el último item)
                    if index < props.items.len() - 1 {
                        li {
                            class: "flex items-center",
                            span {
                                class: "mx-2 text-gray-400",
                                "{separator}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Hook personalizado para generar breadcrumbs automáticamente desde la ruta actual
pub fn use_auto_breadcrumbs() -> Vec<BreadcrumbItem> {
    let current_route = dioxus_router::use_route::<Route>();

    match current_route {
        Route::Index {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: true,
                icon: Some("🏠".to_string()),
            }
        ],

        Route::LoginPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Iniciar Sesión".to_string(),
                route: None,
                active: true,
                icon: Some("🔐".to_string()),
            }
        ],

        Route::RegisterPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Registro".to_string(),
                route: None,
                active: true,
                icon: Some("📝".to_string()),
            }
        ],

        Route::DashboardProducerPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Dashboard".to_string(),
                route: None,
                active: false,
                icon: Some("📊".to_string()),
            },
            BreadcrumbItem {
                label: "Productor".to_string(),
                route: None,
                active: true,
                icon: Some("🌾".to_string()),
            }
        ],

        Route::DashboardConsumerPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Dashboard".to_string(),
                route: None,
                active: false,
                icon: Some("📊".to_string()),
            },
            BreadcrumbItem {
                label: "Consumidor".to_string(),
                route: None,
                active: true,
                icon: Some("🛒".to_string()),
            }
        ],

        Route::DashboardTransporterPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Dashboard".to_string(),
                route: None,
                active: false,
                icon: Some("📊".to_string()),
            },
            BreadcrumbItem {
                label: "Transportista".to_string(),
                route: None,
                active: true,
                icon: Some("🚛".to_string()),
            }
        ],

        Route::DashboardAdminPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Dashboard".to_string(),
                route: None,
                active: false,
                icon: Some("📊".to_string()),
            },
            BreadcrumbItem {
                label: "Administrador".to_string(),
                route: None,
                active: true,
                icon: Some("⚙️".to_string()),
            }
        ],

        Route::BlockchainProducerPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Blockchain".to_string(),
                route: None,
                active: false,
                icon: Some("⛓️".to_string()),
            },
            BreadcrumbItem {
                label: "Productor".to_string(),
                route: None,
                active: true,
                icon: Some("🌾".to_string()),
            }
        ],

        Route::BlockchainConsumerPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Blockchain".to_string(),
                route: None,
                active: false,
                icon: Some("⛓️".to_string()),
            },
            BreadcrumbItem {
                label: "Consumidor".to_string(),
                route: None,
                active: true,
                icon: Some("🛒".to_string()),
            }
        ],

        Route::BlockchainTransporterPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Blockchain".to_string(),
                route: None,
                active: false,
                icon: Some("⛓️".to_string()),
            },
            BreadcrumbItem {
                label: "Transportista".to_string(),
                route: None,
                active: true,
                icon: Some("🚛".to_string()),
            }
        ],

        Route::BlockchainAdminPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Blockchain".to_string(),
                route: None,
                active: false,
                icon: Some("⛓️".to_string()),
            },
            BreadcrumbItem {
                label: "Administrador".to_string(),
                route: None,
                active: true,
                icon: Some("⚙️".to_string()),
            }
        ],

        Route::BlockchainWalletPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Blockchain".to_string(),
                route: None,
                active: false,
                icon: Some("⛓️".to_string()),
            },
            BreadcrumbItem {
                label: "Wallet".to_string(),
                route: None,
                active: true,
                icon: Some("👛".to_string()),
            }
        ],

        Route::BlockchainNftsPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Blockchain".to_string(),
                route: None,
                active: false,
                icon: Some("⛓️".to_string()),
            },
            BreadcrumbItem {
                label: "NFTs".to_string(),
                route: None,
                active: true,
                icon: Some("🎨".to_string()),
            }
        ],

        Route::BlockchainTransactionsPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Blockchain".to_string(),
                route: None,
                active: false,
                icon: Some("⛓️".to_string()),
            },
            BreadcrumbItem {
                label: "Transacciones".to_string(),
                route: None,
                active: true,
                icon: Some("📋".to_string()),
            }
        ],

        Route::BlockchainCreateNftPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Blockchain".to_string(),
                route: None,
                active: false,
                icon: Some("⛓️".to_string()),
            },
            BreadcrumbItem {
                label: "NFTs".to_string(),
                route: Some(Route::BlockchainNftsPage {}),
                active: false,
                icon: Some("🎨".to_string()),
            },
            BreadcrumbItem {
                label: "Crear NFT".to_string(),
                route: None,
                active: true,
                icon: Some("➕".to_string()),
            }
        ],

        Route::ShipmentsPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Envíos".to_string(),
                route: None,
                active: true,
                icon: Some("📦".to_string()),
            }
        ],

        Route::DebugStatusPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Debug".to_string(),
                route: None,
                active: true,
                icon: Some("🔧".to_string()),
            }
        ],

        Route::AccessDeniedPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Acceso Denegado".to_string(),
                route: None,
                active: true,
                icon: Some("🚫".to_string()),
            }
        ],

        Route::VerifyEmailPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Verificar Email".to_string(),
                route: None,
                active: true,
                icon: Some("✉️".to_string()),
            }
        ],

        Route::ResetPasswordPage {} => vec![
            BreadcrumbItem {
                label: "Inicio".to_string(),
                route: Some(Route::Index {}),
                active: false,
                icon: Some("🏠".to_string()),
            },
            BreadcrumbItem {
                label: "Restablecer Contraseña".to_string(),
                route: None,
                active: true,
                icon: Some("🔑".to_string()),
            }
        ],
    }
}

/// Componente automático que usa el hook para generar breadcrumbs
#[component]
pub fn AutoBreadcrumbNavigation() -> Element {
    let breadcrumbs = use_auto_breadcrumbs();

    rsx! {
        BreadcrumbNavigation {
            items: breadcrumbs,
            separator: "›".to_string(),
            show_icons: true,
            class: "mb-6".to_string()
        }
    }
}

/// Componente simplificado para casos básicos
#[component]
pub fn SimpleBreadcrumbNavigation(items: Vec<BreadcrumbItem>) -> Element {
    rsx! {
        BreadcrumbNavigation {
            items: items,
            separator: "/".to_string(),
            show_icons: false,
            class: "text-sm".to_string()
        }
    }
}

/// Función helper para crear breadcrumbs personalizados fácilmente
pub fn create_breadcrumb_item(label: &str, route: Option<Route>, active: bool, icon: Option<&str>) -> BreadcrumbItem {
    BreadcrumbItem {
        label: label.to_string(),
        route,
        active,
        icon: icon.map(|s| s.to_string()),
    }
}

/// Función helper para crear una ruta de breadcrumb desde strings
pub fn create_breadcrumb_path(labels: Vec<&str>, icons: Option<Vec<&str>>, active_index: usize) -> Vec<BreadcrumbItem> {
    labels.into_iter().enumerate().map(|(index, label)| {
        BreadcrumbItem {
            label: label.to_string(),
            route: None, // Por defecto no clickeable, se puede configurar después
            active: index == active_index,
            icon: icons.as_ref().and_then(|i| i.get(index)).map(|s| s.to_string()),
        }
    }).collect()
}
