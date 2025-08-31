use dioxus::prelude::*;

#[component]
pub fn VerifyEmailPage() -> Element {
    rsx! {
        div { class: "min-h-screen flex items-center justify-center bg-gray-50",
            div { class: "max-w-md w-full space-y-8",
                div { class: "text-center",
                    h2 { class: "mt-6 text-3xl font-extrabold text-gray-900",
                        "Verificar Email"
                    }
                    p { class: "mt-2 text-sm text-gray-600",
                        "Hemos enviado un enlace de verificación a tu correo electrónico."
                    }
                }
                div { class: "mt-8 space-y-6",
                    p { class: "text-center text-sm text-gray-500",
                        "Revisa tu bandeja de entrada y haz clic en el enlace para verificar tu cuenta."
                    }
                    div { class: "text-center",
                        button {
                            class: "text-indigo-600 hover:text-indigo-500",
                            onclick: |_| {
                                // Lógica para reenviar email de verificación
                            },
                            "Reenviar email de verificación"
                        }
                    }
                }
            }
        }
    }
}
