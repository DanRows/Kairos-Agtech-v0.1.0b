use dioxus::prelude::*;

#[component]
pub fn RegisterPage() -> Element {
    rsx! { crate::components::RegisterForm {} }
}
