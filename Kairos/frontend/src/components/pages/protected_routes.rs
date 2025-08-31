use dioxus::prelude::*;
use dioxus_router::use_route;
use crate::components::common::{ProtectedDashboard, PublicRoute, ProtectedRoute};
use crate::components::pages::{
    DashboardProducerPage, DashboardConsumerPage, DashboardTransporterPage, DashboardAdminPage,
    Index as IndexPage, LoginPage, RegisterPage
};
use crate::components::pages::{VerifyEmailPage, ResetPasswordPage, AccessDeniedPage};
use crate::pages::{
    blockchain::{BlockchainProducerPage, BlockchainConsumerPage, BlockchainTransporterPage, BlockchainAdminPage, BlockchainWalletPage, BlockchainNftsPage, BlockchainTransactionsPage, BlockchainCreateNftPage},
    shipments::ShipmentsPage,
    debug_status::DebugStatus
};

/// Componente que maneja todas las rutas protegidas con RBAC
#[component]
pub fn ProtectedRoutes() -> Element {
    let current_route = use_route::<crate::Route>();

    match current_route {
        // Rutas públicas
        crate::Route::Index {} => rsx! {
            PublicRoute {
                IndexPage {}
            }
        },
        crate::Route::LoginPage {} => rsx! {
            PublicRoute {
                LoginPage {}
            }
        },
        crate::Route::RegisterPage {} => rsx! {
            PublicRoute {
                RegisterPage {}
            }
        },
        crate::Route::VerifyEmailPage {} => rsx! {
            PublicRoute {
                VerifyEmailPage {}
            }
        },
        crate::Route::ResetPasswordPage {} => rsx! {
            PublicRoute {
                ResetPasswordPage {}
            }
        },
        crate::Route::AccessDeniedPage {} => rsx! {
            PublicRoute {
                AccessDeniedPage {}
            }
        },

        // Dashboard del Productor - Solo para productores
        crate::Route::DashboardProducerPage {} => rsx! {
            ProtectedDashboard {
                allowed_role: "producer".to_string(),
                DashboardProducerPage {}
            }
        },

        // Dashboard del Consumidor - Solo para consumidores
        crate::Route::DashboardConsumerPage {} => rsx! {
            ProtectedDashboard {
                allowed_role: "consumer".to_string(),
                DashboardConsumerPage {}
            }
        },

        // Dashboard del Transportista - Solo para transportistas
        crate::Route::DashboardTransporterPage {} => rsx! {
            ProtectedDashboard {
                allowed_role: "transporter".to_string(),
                DashboardTransporterPage {}
            }
        },

        // Dashboard del Admin - Solo para administradores
        crate::Route::DashboardAdminPage {} => rsx! {
            ProtectedDashboard {
                allowed_role: "admin".to_string(),
                DashboardAdminPage {}
            }
        },

        // Rutas de Blockchain - Requieren autenticación pero no rol específico
        crate::Route::BlockchainProducerPage {} => rsx! {
            ProtectedRoute {
                required_roles: None,
                BlockchainProducerPage {}
            }
        },
        crate::Route::BlockchainConsumerPage {} => rsx! {
            ProtectedRoute {
                required_roles: None,
                BlockchainConsumerPage {}
            }
        },
        crate::Route::BlockchainTransporterPage {} => rsx! {
            ProtectedRoute {
                required_roles: None,
                BlockchainTransporterPage {}
            }
        },
        crate::Route::BlockchainAdminPage {} => rsx! {
            ProtectedRoute {
                required_roles: None,
                BlockchainAdminPage {}
            }
        },
        crate::Route::BlockchainWalletPage {} => rsx! {
            ProtectedRoute {
                required_roles: None,
                BlockchainWalletPage {}
            }
        },
        crate::Route::BlockchainNftsPage {} => rsx! {
            ProtectedRoute {
                required_roles: None,
                BlockchainNftsPage {}
            }
        },
        crate::Route::BlockchainTransactionsPage {} => rsx! {
            ProtectedRoute {
                required_roles: None,
                BlockchainTransactionsPage {}
            }
        },
        crate::Route::BlockchainCreateNftPage {} => rsx! {
            ProtectedRoute {
                required_roles: None,
                BlockchainCreateNftPage {}
            }
        },

        // Página de envíos - Requiere autenticación
        crate::Route::ShipmentsPage {} => rsx! {
            ProtectedRoute {
                required_roles: None,
                ShipmentsPage {}
            }
        },

        // Debug - Solo para administradores
        crate::Route::DebugStatusPage {} => rsx! {
            ProtectedDashboard {
                allowed_role: "admin".to_string(),
                DebugStatus {}
            }
        }
    }
}
