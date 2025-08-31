use dioxus::prelude::*;

use web_sys;
use web_sys::js_sys;

/// Información sobre el estado de rate limiting
#[derive(Clone, Debug)]
pub struct RateLimitInfo {
    pub limit: Option<u32>,
    pub remaining: Option<u32>,
    pub reset_time: Option<u64>,
    pub retry_after: Option<u32>,
}

/// Estados del rate limit handler
#[derive(Clone, PartialEq, Debug)]
pub enum RateLimitState {
    Normal,
    ApproachingLimit,
    Limited,
    Retrying,
}

/// Props para el componente RateLimitHandler
#[derive(Props, Clone, PartialEq)]
pub struct RateLimitHandlerProps {
    /// Si mostrar indicadores visuales
    #[props(optional)]
    pub show_indicator: Option<bool>,
    /// Umbral para mostrar advertencia (porcentaje)
    #[props(optional)]
    pub warning_threshold: Option<f32>,
    /// Mensaje personalizado para rate limit
    #[props(optional)]
    pub rate_limit_message: Option<String>,
}

/// Hook personalizado para gestionar rate limiting
pub fn use_rate_limit_handler() -> (RateLimitState, RateLimitInfo, Callback<()>) {
    let rate_limit_state = use_signal(|| RateLimitState::Normal);
    let rate_limit_info = use_signal(|| RateLimitInfo {
        limit: None,
        remaining: None,
        reset_time: None,
        retry_after: None,
    });

    // Clonamos para usar en closures
    let rate_limit_state_clone = rate_limit_state.clone();
    let mut rate_limit_info_clone = rate_limit_info.clone();

    // Función para actualizar información de rate limiting
    let update_rate_limit_info = move |headers: &web_sys::Headers| {
        let mut info = rate_limit_info();

        // Leer headers de rate limiting
        if let Ok(Some(limit)) = headers.get("x-ratelimit-limit") {
            if let Ok(limit_num) = limit.parse::<u32>() {
                info.limit = Some(limit_num);
            }
        }

        if let Ok(Some(remaining)) = headers.get("x-ratelimit-remaining") {
            if let Ok(remaining_num) = remaining.parse::<u32>() {
                info.remaining = Some(remaining_num);
            }
        }

        if let Ok(Some(reset)) = headers.get("x-ratelimit-reset") {
            if let Ok(reset_num) = reset.parse::<u64>() {
                info.reset_time = Some(reset_num);
            }
        }

        if let Ok(Some(retry_after)) = headers.get("retry-after") {
            if let Ok(retry_num) = retry_after.parse::<u32>() {
                info.retry_after = Some(retry_num);
            }
        }

        let info_copy = info.clone();
        let _ = rate_limit_info_clone.set(info_copy);

        // Actualizar estado basado en la información
        update_rate_limit_state(&mut rate_limit_state_clone.clone(), &info);
    };

    // Función para manejar respuesta HTTP
    let _handle_response = {
        let mut update_fn = update_rate_limit_info.clone();
        let mut rate_limit_state_clone_inner = rate_limit_state_clone.clone();
        move |response: &web_sys::Response| {
            // Actualizar información de rate limiting desde headers
            update_fn(&response.headers());

            // Manejar respuesta 429 específicamente
            if response.status() == 429 {
                web_sys::console::warn_1(&"🚦 Rate limit alcanzado (429)".into());
                let _ = rate_limit_state_clone_inner.set(RateLimitState::Limited);

                // Mostrar notificación al usuario
                if let Some(window) = web_sys::window() {
                    if let Ok(Some(local_storage)) = window.local_storage() {
                        let _ = local_storage.set_item("LAST_RATE_LIMIT", &js_sys::Date::now().to_string());
                    }
                }
            }
        }
    };

    // Función para resetear estado
    let mut reset_state = {
        let mut rate_limit_state_clone_inner = rate_limit_state_clone.clone();
        let mut rate_limit_info_clone_inner = rate_limit_info_clone.clone();
        move || {
            let _ = rate_limit_state_clone_inner.set(RateLimitState::Normal);
            let _ = rate_limit_info_clone_inner.set(RateLimitInfo {
                limit: None,
                remaining: None,
                reset_time: None,
                retry_after: None,
            });
        }
    };

    (rate_limit_state(), rate_limit_info(), Callback::new(move |_| reset_state()))
}

/// Función helper para actualizar el estado basado en la información de rate limiting
fn update_rate_limit_state(state: &mut Signal<RateLimitState>, info: &RateLimitInfo) {
    if let (Some(limit), Some(remaining)) = (info.limit, info.remaining) {
        let usage_percentage = ((limit - remaining) as f32 / limit as f32) * 100.0;

        let new_state = if info.retry_after.is_some() || usage_percentage >= 100.0 {
            RateLimitState::Limited
        } else if usage_percentage >= 80.0 {
            RateLimitState::ApproachingLimit
        } else {
            RateLimitState::Normal
        };

        // Solo intentar set si es diferente para evitar loops
        if state() != new_state {
            let _ = state.set(new_state);
        }
    }
}

/// Hook para interceptar requests HTTP y manejar rate limiting
pub fn use_rate_limit_interceptor() -> impl Fn(&web_sys::Response) {
    let (_, _, handle_response) = use_rate_limit_handler();

    move |_response: &web_sys::Response| {
        // Llamar a handle_response con el response
        handle_response.call(());
    }
}

/// Componente principal RateLimitHandler
#[component]
pub fn RateLimitHandler(props: RateLimitHandlerProps) -> Element {
    let (rate_limit_state, rate_limit_info, reset_handler) = use_rate_limit_handler();

    let show_indicator = props.show_indicator.unwrap_or(true);
    let warning_threshold = props.warning_threshold.unwrap_or(80.0);

    if !show_indicator {
        return rsx! { div {} };
    }

        // Determinar colores y mensajes según estado
    let (bg_color, text_color, message, icon, show_reset) = match rate_limit_state {
        RateLimitState::Normal => {
            // Solo mostrar si tenemos información de rate limiting
            if rate_limit_info.limit.is_some() && rate_limit_info.remaining.is_some() {
                let limit = rate_limit_info.limit.unwrap();
                let remaining = rate_limit_info.remaining.unwrap();
                let usage_percentage = ((limit - remaining) as f32 / limit as f32) * 100.0;

                if usage_percentage >= warning_threshold {
                    (
                        "bg-yellow-500".to_string(),
                        "text-black".to_string(),
                        format!("⚠️ {}% de uso de API", usage_percentage as u32),
                        "⚡".to_string(),
                        false
                    )
                } else {
                    return rsx! { div {} }; // No mostrar si está normal
                }
            } else {
                return rsx! { div {} }; // No mostrar si no hay información
            }
        },
        RateLimitState::ApproachingLimit => {
            let limit = rate_limit_info.limit.unwrap_or(0);
            let remaining = rate_limit_info.remaining.unwrap_or(0);
            (
                "bg-orange-500".to_string(),
                "text-white".to_string(),
                format!("🟠 {} requests restantes de {}", remaining, limit),
                "⚠️".to_string(),
                false
            )
        },
        RateLimitState::Limited => {
            let retry_after = rate_limit_info.retry_after.unwrap_or(60);
            (
                "bg-red-600".to_string(),
                "text-white".to_string(),
                format!("🚦 Límite de API alcanzado. Reintentar en {} segundos", retry_after),
                "🚫".to_string(),
                true
            )
        },
        RateLimitState::Retrying => (
            "bg-blue-600".to_string(),
            "text-white".to_string(),
            "🔄 Reintentando petición...".to_string(),
            "🔄".to_string(),
            false
        )
    };

    rsx! {
        div {
            class: "rate-limit-indicator fixed top-16 right-4 z-40 max-w-sm",
            style: "pointer-events: auto;",

            div {
                class: "flex items-center gap-3 px-4 py-3 rounded-lg shadow-lg {bg_color} {text_color} text-sm transition-all duration-300",
                onclick: move |_| {
                    if matches!(rate_limit_state, RateLimitState::Limited) && show_reset {
                        reset_handler.call(());
                    }
                },

                // Icono
                span { class: "text-lg flex-shrink-0", "{icon}" }

                // Mensaje
                div {
                    class: "flex-1 min-w-0",
                    p { class: "text-sm font-medium truncate", "{message}" }

                    // Información adicional para estado limitado
                    {
                        let reset_message = if matches!(rate_limit_state, RateLimitState::Limited) && rate_limit_info.reset_time.is_some() {
                            let reset_time = rate_limit_info.reset_time.unwrap_or(0);
                            let now = js_sys::Date::now() as u64 / 1000;
                            let seconds_until_reset = if reset_time > now { reset_time - now } else { 0 };
                            format!("Reinicio en: {}min {}s", seconds_until_reset / 60, seconds_until_reset % 60)
                        } else {
                            String::new()
                        };

                        if !reset_message.is_empty() {
                            rsx! {
                                p { class: "text-xs opacity-90 mt-1", "{reset_message}" }
                            }
                        } else {
                            rsx! { div {} }
                        }
                    }
                }

                // Botón de cerrar/reset (solo para estado limitado)
                if show_reset {
                    button {
                        class: "ml-2 p-1 rounded hover:bg-black hover:bg-opacity-20 transition-colors",
                        onclick: move |_| reset_handler.call(()),
                        "✕"
                    }
                }
            }

            // Tooltip con más información
            div {
                class: "absolute top-full mt-2 right-0 bg-gray-900 text-white text-xs px-3 py-2 rounded shadow-lg opacity-0 hover:opacity-100 transition-opacity duration-200 max-w-xs",
                match rate_limit_state {
                    RateLimitState::Normal => "API funcionando normalmente".to_string(),
                    RateLimitState::ApproachingLimit => "Estás cerca del límite de requests. Reduce la frecuencia.".to_string(),
                    RateLimitState::Limited => "Has alcanzado el límite de requests. Espera antes de continuar.".to_string(),
                    RateLimitState::Retrying => "Reintentando automáticamente la petición...".to_string(),
                }
            }
        }
    }
}

/// Componente simplificado para uso básico
#[component]
pub fn SimpleRateLimitHandler() -> Element {
    rsx! {
        RateLimitHandler {
            show_indicator: true,
            warning_threshold: 80.0,
            rate_limit_message: "Has alcanzado el límite de requests".to_string()
        }
    }
}

/// Función helper para crear un interceptor de rate limiting
pub fn create_rate_limit_interceptor() -> Box<dyn Fn(&web_sys::Response)> {
    Box::new(move |response: &web_sys::Response| {
        // Esta función se puede usar para interceptar responses en el servicio API
        if response.status() == 429 {
            web_sys::console::warn_1(&"🚦 Rate limit interceptado en response".into());

            // Aquí se podría mostrar una notificación global
            // o actualizar un estado global de rate limiting
        }

        // Actualizar información de rate limiting desde headers
        if let Ok(Some(limit)) = response.headers().get("x-ratelimit-limit") {
            web_sys::console::log_1(&format!("📊 Rate limit: {}", limit).into());
        }
        if let Ok(Some(remaining)) = response.headers().get("x-ratelimit-remaining") {
            web_sys::console::log_1(&format!("📊 Remaining: {}", remaining).into());
        }
    })
}

/// Hook para obtener información formateada de rate limiting
pub fn use_rate_limit_info() -> String {
    // Esta función podría leer de un estado global o localStorage
    // información sobre el estado actual de rate limiting

    if let Some(window) = web_sys::window() {
        if let Ok(Some(local_storage)) = window.local_storage() {
            if let Ok(Some(last_rate_limit)) = local_storage.get_item("LAST_RATE_LIMIT") {
                return format!("Último límite alcanzado: {}", last_rate_limit);
            }
        }
    }

    "Sin información de rate limiting".to_string()
}

/// Componente para mostrar estadísticas detalladas de rate limiting
#[component]
pub fn RateLimitStatsCard() -> Element {
    let rate_limit_info = use_rate_limit_info();

    rsx! {
        div {
            class: "bg-white rounded-lg shadow-md p-6 border",
            div {
                class: "flex items-center justify-between mb-4",
                h3 { class: "text-lg font-semibold text-gray-800", "Estado de Rate Limiting" }

                div {
                    class: "w-3 h-3 bg-green-500 rounded-full"
                }
            }

            div {
                class: "space-y-3",
                p { class: "text-sm text-gray-600", "{rate_limit_info}" }

                div {
                    class: "grid grid-cols-2 gap-4 mt-4",
                    div {
                        class: "text-center",
                        p { class: "text-2xl font-bold text-blue-600", "∞" }
                        p { class: "text-xs text-gray-500", "Requests/hora" }
                    }
                    div {
                        class: "text-center",
                        p { class: "text-2xl font-bold text-green-600", "100%" }
                        p { class: "text-xs text-gray-500", "Disponible" }
                    }
                }
            }
        }
    }
}
