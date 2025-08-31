use dioxus::prelude::*;

#[component]
pub fn VerifyEmailPage() -> Element {
    rsx! { crate::pages::auth::verify_email::VerifyEmailPage {} }
}

#[component]
pub fn ResetPasswordPage() -> Element {
    rsx! { crate::pages::auth::reset_password::ResetPasswordPage {} }
}

#[component]
pub fn DebugStatusPage() -> Element {
    rsx! { crate::pages::debug_status::DebugStatus {} }
}

#[component]
pub fn AccessDeniedPage() -> Element {
    rsx! {
        div { class: "p-8 text-center",
            h1 { class: "text-2xl font-bold", "Acceso denegado" }
            p { "No tienes permisos para acceder a esta sección." }
            a { href: "/login", class: "text-blue-600 underline", "Volver al login" }
        }
    }
}
