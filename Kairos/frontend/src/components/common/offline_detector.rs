use dioxus::prelude::*;

use wasm_bindgen::JsCast;

/// Estado del detector offline
#[derive(Clone, PartialEq, Debug)]
pub enum OfflineState {
    Online,
    Offline,
    Reconnecting,
}

/// Request pendiente para reintentar cuando se reconecte
#[derive(Clone, Debug)]
pub struct PendingRequest {
    pub id: String,
    pub method: String,
    pub url: String,
    pub body: Option<String>,
    pub timestamp: u64,
    pub retry_count: u32,
}

/// Hook personalizado para gestionar el estado offline y queue de requests
pub fn use_offline_detector() -> (OfflineState, Signal<Vec<PendingRequest>>, Callback<()>) {
    let offline_state = use_signal(|| OfflineState::Online);
    let pending_requests = use_signal(|| Vec::new());

    // Configurar listeners de eventos
    use_effect(move || {
        let mut state_clone = offline_state.clone();
        let _pending_requests_clone = pending_requests;

        // Listener para evento online
        let online_callback = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
            web_sys::console::log_1(&"📡 Evento 'online' recibido".into());
            let current = state_clone();
            if matches!(current, OfflineState::Offline | OfflineState::Reconnecting) {
                web_sys::console::log_1(&"🌐 Conexión restaurada".into());
                state_clone.set(OfflineState::Online);
            }
        }) as Box<dyn FnMut()>);

        // Listener para evento offline
        let offline_callback = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
            web_sys::console::log_1(&"📡 Evento 'offline' recibido".into());
            state_clone.set(OfflineState::Offline);
        }) as Box<dyn FnMut()>);

        if let Some(window) = web_sys::window() {
            let _ = window.add_event_listener_with_callback("online", online_callback.as_ref().unchecked_ref());
            let _ = window.add_event_listener_with_callback("offline", offline_callback.as_ref().unchecked_ref());

            // Verificación inicial
            let navigator = window.navigator();
            let online = navigator.on_line();
            if online {
                state_clone.set(OfflineState::Online);
            } else {
                state_clone.set(OfflineState::Offline);
            }

            // Mantener referencias
            online_callback.forget();
            offline_callback.forget();
        }
    });

    // Función para verificar conectividad
    let _check_connectivity = {
        let mut state_clone = offline_state.clone();
        move || {
            if let Some(window) = web_sys::window() {
                let navigator = window.navigator();
                let online = navigator.on_line();

                if online {
                    let current = state_clone();
                    if matches!(current, OfflineState::Offline | OfflineState::Reconnecting) {
                        web_sys::console::log_1(&"🌐 Conexión restaurada".into());
                        state_clone.set(OfflineState::Online);
                    }
                } else {
                    let current = state_clone();
                    if matches!(current, OfflineState::Online) {
                        web_sys::console::log_1(&"📡 Sin conexión - activando modo offline".into());
                        state_clone.set(OfflineState::Offline);
                    }
                }
            }
        }
    };

    // Función para verificar conectividad (devuelve un closure)
    let mut check_fn = {
        let mut state_clone = offline_state.clone();
        move || {
            if let Some(window) = web_sys::window() {
                let navigator = window.navigator();
                let online = navigator.on_line();

                if online {
                    let current = state_clone();
                    if matches!(current, OfflineState::Offline | OfflineState::Reconnecting) {
                        state_clone.set(OfflineState::Online);
                    }
                } else {
                    let current = state_clone();
                    if matches!(current, OfflineState::Online) {
                        state_clone.set(OfflineState::Offline);
                    }
                }
            }
        }
    };

    // Retornar estado, requests pendientes y función para forzar verificación
    (offline_state(), pending_requests, Callback::new(move |_| check_fn()))
}

/// Props para el componente OfflineDetector
#[derive(Props, Clone, PartialEq)]
pub struct OfflineDetectorProps {
    /// Si mostrar el banner cuando esté offline
    #[props(optional)]
    pub show_banner: Option<bool>,
    /// Si mostrar contador de requests pendientes
    #[props(optional)]
    pub show_pending_count: Option<bool>,
    /// Mensaje personalizado para offline
    #[props(optional)]
    pub offline_message: Option<String>,
    /// Contenido adicional a mostrar cuando esté offline
    pub children: Element,
}

/// Componente principal OfflineDetector
#[component]
pub fn OfflineDetector(props: OfflineDetectorProps) -> Element {
    let (offline_state, pending_requests, force_check) = use_offline_detector();

    let show_banner = props.show_banner.unwrap_or(true);
    let show_pending_count = props.show_pending_count.unwrap_or(true);
    let offline_message = props.offline_message.unwrap_or_else(|| "Sin conexión a internet".to_string());

    // Solo mostrar si está offline y se debe mostrar el banner
    if !show_banner || matches!(offline_state, OfflineState::Online) {
        return rsx! { div {} };
    }

    let pending_count = pending_requests().len();

    rsx! {
        div {
            class: "offline-detector-banner fixed top-0 left-0 right-0 z-50 bg-red-600 text-white shadow-lg",
            style: "pointer-events: auto;",

            div {
                class: "max-w-7xl mx-auto px-4 py-3 flex items-center justify-between",

                div {
                    class: "flex items-center gap-3",
                    // Icono de desconexión
                    div {
                        class: "flex items-center gap-2",
                        span { class: "text-xl", "📡" }
                        span { class: "font-medium", "{offline_message}" }
                    }

                    // Estado de reconexión
                    if matches!(offline_state, OfflineState::Reconnecting) {
                        div {
                            class: "flex items-center gap-2 ml-4",
                            div {
                                class: "w-4 h-4 border-2 border-white border-t-transparent rounded-full animate-spin"
                            }
                            span { class: "text-sm", "Reconectando..." }
                        }
                    }

                    // Contador de requests pendientes
                    if show_pending_count && pending_count > 0 {
                        {
                            let pending_text = if pending_count == 1 {
                                format!("{} pendiente", pending_count)
                            } else {
                                format!("{} pendientes", pending_count)
                            };
                            rsx! {
                                div {
                                    class: "ml-4 px-2 py-1 bg-red-700 rounded-full text-xs font-medium",
                                    "{pending_text}"
                                }
                            }
                        }
                    }
                }

                div {
                    class: "flex items-center gap-2",
                    // Botón para verificar conexión
                    button {
                        class: "px-3 py-1 bg-white text-red-600 rounded-md text-sm font-medium hover:bg-gray-100 transition-colors",
                        onclick: move |_| force_check.call(()),
                        "Verificar"
                    }
                }
            }

            // Contenido adicional personalizado
            {
                if let Ok(children) = &props.children {
                    rsx! {
                        div { class: "border-t border-red-500 bg-red-700",
                            div { class: "max-w-7xl mx-auto px-4 py-2",
                                {children.clone()}
                            }
                        }
                    }
                } else {
                    rsx! { div {} }
                }
            }
        }
    }
}

/// Hook para agregar requests a la queue cuando falle por estar offline
pub fn use_offline_queue() -> impl FnMut(String, String, Option<String>) {
    let (_, mut pending_requests, _) = use_offline_detector();

    move |method: String, url: String, body: Option<String>| {
        if let Some(window) = web_sys::window() {
            let navigator = window.navigator();
            if !navigator.on_line() {
                let request_id = format!("req_{}", web_sys::js_sys::Date::now() as u64);
                let timestamp = web_sys::js_sys::Date::now() as u64;

                let pending_request = PendingRequest {
                    id: request_id.clone(),
                    method: method.clone(),
                    url: url.clone(),
                    body: body.clone(),
                    timestamp,
                    retry_count: 0,
                };

                let mut requests = pending_requests();
                requests.push(pending_request);
                let _ = pending_requests.set(requests);

                web_sys::console::log_1(&format!("📝 Request encolado para modo offline: {} {}", method, url).into());
            }
        }
    }
}

/// Componente para mostrar información detallada sobre el estado offline
#[component]
pub fn OfflineStatusCard() -> Element {
    let (offline_state, pending_requests, force_check) = use_offline_detector();
    let pending_count = pending_requests().len();

    rsx! {
        div {
            class: "bg-white rounded-lg shadow-md p-6 border",
            div {
                class: "flex items-center justify-between mb-4",
                h3 { class: "text-lg font-semibold text-gray-800", "Estado de Conexión" }

                div {
                    class: "flex items-center gap-2",
                    match offline_state {
                        OfflineState::Online => rsx! {
                            span { class: "w-3 h-3 bg-green-500 rounded-full" }
                            span { class: "text-sm text-green-600 font-medium", "Conectado" }
                        },
                        OfflineState::Offline => rsx! {
                            span { class: "w-3 h-3 bg-red-500 rounded-full" }
                            span { class: "text-sm text-red-600 font-medium", "Sin conexión" }
                        },
                        OfflineState::Reconnecting => rsx! {
                            span { class: "w-3 h-3 bg-yellow-500 rounded-full animate-pulse" }
                            span { class: "text-sm text-yellow-600 font-medium", "Reconectando" }
                        }
                    }
                }
            }

            if pending_count > 0 {
                div {
                    class: "mb-4 p-3 bg-yellow-50 border border-yellow-200 rounded-lg",
                    div { class: "flex items-center gap-2",
                        span { "⚠️" }
                        {
                            let action_text = if pending_count == 1 {
                                format!("{} acción pendiente", pending_count)
                            } else {
                                format!("{} acciones pendientes", pending_count)
                            };
                            rsx! {
                                span { class: "text-sm text-yellow-800", "{action_text}" }
                            }
                        }
                    }
                }
            }

            div {
                class: "flex justify-between items-center",
                button {
                    class: "px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 transition-colors text-sm",
                    onclick: move |_| force_check.call(()),
                    "Verificar conexión"
                }

                if matches!(offline_state, OfflineState::Offline) {
                    span { class: "text-xs text-gray-500",
                        "Las acciones se procesarán cuando se restaure la conexión"
                    }
                }
            }
        }
    }
}