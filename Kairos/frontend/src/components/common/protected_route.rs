use dioxus::prelude::*;
use dioxus_router::use_navigator;
use crate::services::auth::{is_authenticated, get_role_from_token};
use crate::Route;

/// Componente que protege rutas basadas en autenticación y roles
#[component]
pub fn ProtectedRoute(
    children: Element,
    required_roles: Option<Vec<String>>,
    redirect_to: Option<Route>
) -> Element {
    let navigator = use_navigator();

    web_sys::console::log_1(&"🔐 ProtectedRoute: Verificando permisos...".into());

    // Verificar autenticación de manera síncrona
    if !is_authenticated() {
        web_sys::console::log_1(&"🔒 Usuario no autenticado - Redirigiendo inmediatamente".into());

        // Redirección síncrona inmediata
        let redirect_route = redirect_to.unwrap_or(Route::LoginPage {});
        navigator.replace(redirect_route);

        return rsx! {
            div { class: "flex items-center justify-center min-h-screen",
                div { class: "text-center",
                    div { class: "text-blue-600 text-6xl mb-4", "🔄" }
                    h2 { class: "text-xl font-bold mb-2", "Redirigiendo..." }
                    p { class: "text-gray-600", "Verificando autenticación" }
                }
            }
        };
    }

    // Verificar roles si se especifican
    if let Some(ref required) = required_roles {
        if let Some(user_role) = get_role_from_token() {
            if !required.contains(&user_role) {
                web_sys::console::log_1(&format!("🚫 Acceso denegado. Rol '{}' no autorizado para roles requeridos: {:?}", user_role, required).into());

                // Redirección síncrona inmediata
                navigator.replace(Route::AccessDeniedPage {});

                return rsx! {
                    div { class: "flex items-center justify-center min-h-screen",
                        div { class: "text-center",
                            div { class: "text-red-600 text-6xl mb-4", "🚫" }
                            h2 { class: "text-xl font-bold mb-2", "Acceso Denegado" }
                            h3 { class: "text-lg mb-2", "Rol requerido: {required.join(\", \")}" }
                            p { class: "text-gray-600", "Tu rol actual: {user_role}" }
                            p { class: "text-sm text-gray-500 mt-4", "Redirigiendo..." }
                        }
                    }
                };
            }
        } else {
            web_sys::console::log_1(&"⚠️ No se pudo determinar el rol del usuario".into());

            // Redirección síncrona inmediata
            navigator.replace(Route::LoginPage {});

            return rsx! {
                div { class: "flex items-center justify-center min-h-screen",
                    div { class: "text-center",
                        div { class: "text-orange-600 text-6xl mb-4", "⚠️" }
                        h2 { class: "text-xl font-bold mb-2", "Error de Autenticación" }
                        p { class: "text-gray-600", "No se pudo verificar tu rol" }
                        p { class: "text-sm text-gray-500 mt-4", "Redirigiendo al login..." }
                    }
                }
            };
        }
    }

    // Usuario autenticado y autorizado
    web_sys::console::log_1(&"✅ Acceso autorizado - Mostrando contenido".into());
    children
}

/// Componente específico para proteger dashboards basados en roles
#[component]
pub fn ProtectedDashboard(
    children: Element,
    allowed_role: String
) -> Element {
    web_sys::console::log_1(&format!("🛡️ ProtectedDashboard: Verificando acceso para rol '{}'", allowed_role).into());

    rsx! {
        ProtectedRoute {
            required_roles: Some(vec![allowed_role]),
            children: children
        }
    }
}

/// Componente para rutas públicas (no requieren autenticación)
#[component]
pub fn PublicRoute(children: Element) -> Element {
    children
}
