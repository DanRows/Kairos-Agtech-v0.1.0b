use dioxus::prelude::*;

#[component]
pub fn ResetPasswordPage() -> Element {
    rsx! {
        div { class: "min-h-screen flex items-center justify-center bg-gray-50",
            div { class: "max-w-md w-full space-y-8",
                div { class: "text-center",
                    h2 { class: "mt-6 text-3xl font-extrabold text-gray-900",
                        "Restablecer Contraseña"
                    }
                    p { class: "mt-2 text-sm text-gray-600",
                        "Ingresa tu nueva contraseña."
                    }
                }
                form { class: "mt-8 space-y-6",
                    div {
                        label { class: "block text-sm font-medium text-gray-700",
                            "Nueva contraseña"
                        }
                        input {
                            r#type: "password",
                            class: "mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:outline-none focus:ring-indigo-500 focus:border-indigo-500",
                            placeholder: "Ingresa tu nueva contraseña"
                        }
                    }
                    div {
                        label { class: "block text-sm font-medium text-gray-700",
                            "Confirmar contraseña"
                        }
                        input {
                            r#type: "password",
                            class: "mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:outline-none focus:ring-indigo-500 focus:border-indigo-500",
                            placeholder: "Confirma tu nueva contraseña"
                        }
                    }
                    div {
                        button {
                            r#type: "submit",
                            class: "group relative w-full flex justify-center py-2 px-4 border border-transparent text-sm font-medium rounded-md text-white bg-indigo-600 hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-indigo-500",
                            "Restablecer contraseña"
                        }
                    }
                }
            }
        }
    }
}
