use dioxus::prelude::*;

#[component]
pub fn FormSubmitButton(
    #[props(optional)] loading: Option<bool>,
    #[props(optional)] disabled: Option<bool>,
    #[props(optional)] class: Option<String>,
    loading_text: String,
    default_text: String,
) -> Element {
    let is_loading = loading.unwrap_or(false);
    let is_disabled = disabled.unwrap_or(false) || is_loading;
    let button_class = class.unwrap_or_else(|| "btn btn-primary".to_string());
    
    rsx! {
        button { 
            class: "{button_class}", 
            r#type: "submit", 
            disabled: is_disabled,
            if is_loading { 
                span { class: "loading-spinner" }
                " {loading_text}" 
            } else { 
                {default_text} 
            }
        }
    }
}

#[component]
pub fn LoadingSpinner(
    #[props(optional)] size: Option<String>,
    #[props(optional)] color: Option<String>,
) -> Element {
    let size_class = match size.as_deref() {
        Some("sm") => "loading-spinner-sm",
        Some("lg") => "loading-spinner-lg",
        Some("xl") => "loading-spinner-xl",
        _ => "loading-spinner",
    };
    
    let color_class = color.unwrap_or_else(|| "text-blue-600".to_string());
    
    rsx! {
        div { 
            class: "{size_class} {color_class}",
            // SVG spinner básico
            svg {
                class: "animate-spin",
                xmlns: "http://www.w3.org/2000/svg",
                fill: "none",
                view_box: "0 0 24 24",
                circle {
                    class: "opacity-25",
                    cx: "12",
                    cy: "12",
                    r: "10",
                    stroke: "currentColor",
                    stroke_width: "4"
                }
                path {
                    class: "opacity-75",
                    fill: "currentColor",
                    d: "M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                }
            }
        }
    }
}

#[component]
pub fn LoadingState(
    #[props(optional)] message: Option<String>,
    #[props(optional)] center: Option<bool>,
) -> Element {
    let default_message = "Cargando...".to_string();
    let loading_message = message.unwrap_or(default_message);
    let should_center = center.unwrap_or(true);
    
    let container_class = if should_center {
        "flex flex-col items-center justify-center py-8"
    } else {
        "flex items-center space-x-2"
    };
    
    rsx! {
        div { 
            class: "{container_class}",
            LoadingSpinner { size: "lg" }
            if should_center {
                p { class: "mt-4 text-gray-600", {loading_message} }
            } else {
                span { class: "text-gray-600", {loading_message} }
            }
        }
    }
}

#[component]
pub fn PageLoader(
    #[props(optional)] message: Option<String>,
) -> Element {
    let loading_message = message.unwrap_or_else(|| "Cargando página...".to_string());
    
    rsx! {
        div { 
            class: "min-h-screen flex items-center justify-center",
            LoadingState { 
                message: loading_message,
                center: true 
            }
        }
    }
}
