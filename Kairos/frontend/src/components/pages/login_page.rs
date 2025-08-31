use dioxus::prelude::*;
use crate::hooks::use_flash_message;

#[component]
pub fn LoginPage() -> Element {
    let flash_banner = use_flash_message();
    rsx! {
        {flash_banner}
        crate::components::LoginForm {}
    }
}
