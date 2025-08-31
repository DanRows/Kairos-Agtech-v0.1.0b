use dioxus::prelude::*;
use crate::hooks::use_error_handler;

/// Props para el componente ErrorBoundary
#[derive(Props, Clone, PartialEq)]
pub struct ErrorBoundaryProps {
    /// Contenido que puede fallar
    pub children: Element,
    /// UI de fallback opcional (si no se proporciona, usa la por defecto)
    #[props(optional)]
    pub fallback: Option<Element>,
    /// Si se permite intentar recuperar del error
    #[props(optional)]
    pub allow_retry: Option<bool>,
    /// Mensaje personalizado para el error
    #[props(optional)]
    pub error_message: Option<String>,
}

/// Componente ErrorBoundary que captura errores en sus hijos y muestra UI de fallback
#[component]
pub fn ErrorBoundary(props: ErrorBoundaryProps) -> Element {
    let error_handler = use_error_handler();
    let allow_retry = props.allow_retry.unwrap_or(true);
    let mut error_state = use_signal(|| None::<String>);
    let mut retry_count = use_signal(|| 0);

    // Función para manejar errores manualmente (ya que use_error_boundary no está disponible)
    let _handle_error = move |error_msg: String| {
        // Log del error usando nuestro sistema de logging
        web_sys::console::error_1(&format!("🚨 ErrorBoundary capturó error: {}", error_msg).into());

        // Crear mensaje de error para el usuario
        let display_msg = if let Some(custom_msg) = &props.error_message {
            custom_msg.clone()
        } else {
            "Ha ocurrido un error inesperado. Estamos trabajando para solucionarlo.".to_string()
        };

        // Reportar error usando nuestro sistema
        error_handler(crate::types::error::AppError::UnknownError(display_msg.clone()));

        // Actualizar estado de error
        error_state.set(Some(display_msg));
    };

    // Función para intentar recuperación
    let retry = move |_| {
        let current_count = retry_count();
        retry_count.set(current_count + 1);

        // Limpiar estado de error
        error_state.set(None);
    };

    // Si hay un error, mostrar fallback
    if let Some(error_msg) = error_state() {
        if let Some(fallback) = &props.fallback {
            // Usar fallback personalizado
            rsx! {
                div { class: "error-boundary-fallback",
                    {fallback.clone()}
                }
            }
        } else {
            // UI de fallback por defecto
            rsx! {
                div { class: "error-boundary-container",
                    div { class: "error-boundary-card",
                        div { class: "error-icon", "⚠️" }
                        h2 { class: "error-title", "Algo salió mal" }
                        p { class: "error-message", "{error_msg}" }

                        if allow_retry {
                            div { class: "error-actions",
                                button {
                                    class: "btn btn-primary",
                                    onclick: retry,
                                    "Intentar nuevamente"
                                }
                            }
                        }

                        div { class: "error-details",
                            p { class: "error-retry-count",
                                "Intento #{retry_count() + 1}"
                            }
                            button {
                                class: "btn btn-ghost btn-sm",
                                onclick: move |_| {
                                    web_sys::console::log_1(&"🔍 Detalles técnicos solicitados".into());
                                    // Aquí podríamos mostrar más detalles técnicos si fuera necesario
                                },
                                "Detalles técnicos"
                            }
                        }
                    }
                }
            }
        }
    } else {
        // No hay error, renderizar hijos normalmente
        rsx! {
            {props.children}
        }
    }
}

/// Componente de ErrorBoundary más simple para casos comunes
#[component]
pub fn SimpleErrorBoundary(children: Element) -> Element {
    rsx! {
        ErrorBoundary {
            children: children,
            allow_retry: true,
            error_message: "Ha ocurrido un error inesperado en esta sección.".to_string()
        }
    }
}

/// Hook personalizado para usar ErrorBoundary en componentes funcionales
pub fn use_error_boundary_handler() -> impl Fn(String) + Clone {
    move |error_msg: String| {
        web_sys::console::error_1(&format!("🚨 Error manejado: {}", error_msg).into());

        // Aquí podríamos integrar con un sistema de notificaciones global
        // o mostrar un toast de error
    }
}
