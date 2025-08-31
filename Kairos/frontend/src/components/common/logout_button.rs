use dioxus::prelude::*;
use crate::services::auth::logout_direct;

#[derive(Props, Clone, PartialEq)]
pub struct LogoutButtonProps {
    #[props(default = "Cerrar sesión".to_string())]
    pub text: String,
    #[props(default = "btn btn-outline".to_string())]
    pub class: String,
    #[props(default = false)]
    pub loading: bool,
}

#[component]
pub fn LogoutButton(props: LogoutButtonProps) -> Element {
    rsx! {
        button { 
            class: "{props.class}",
            disabled: props.loading,
            onclick: move |_| logout_direct(),
            {if props.loading { "Cerrando..." } else { &props.text }}
        }
    }
}
