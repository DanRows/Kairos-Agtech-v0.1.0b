use dioxus::prelude::*;
use dioxus_router::hooks::use_navigator;
use crate::components::common::{NotificationBanner, NotificationKind};
use web_sys::window;
use crate::hooks::{use_i18n, use_form_submission, submit_auth_request};
use crate::i18n::translations::get_translation;
use crate::assets::LOGO_SVG;


#[component]
pub fn LoginForm(
    #[props(optional)] on_success: Option<EventHandler<()>>,
    #[props(optional)] on_error: Option<EventHandler<String>>,
) -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut email_touched = use_signal(|| false);
    let mut password_touched = use_signal(|| false);
    let mut show_password = use_signal(|| false);
    let form_state = use_form_submission();
    let navigate = use_navigator();
    let mut notice: Signal<Option<(NotificationKind, String)>> = use_signal(|| None);
    let lang = use_i18n();

    // Validaciones en tiempo real
    let email_valid = move || {
        let email_value = email();
        let is_valid = email_value.is_empty() ||
                      email_value.contains('@') &&
                      email_value.contains('.') &&
                      email_value.len() >= 5;
        is_valid
    };

    let password_valid = move || {
        let password_value = password();
        password_value.is_empty() || password_value.len() >= 1
    };

    let form_valid = move || {
        !email().is_empty() && email_valid() && password_valid()
    };

    // Obtener traducciones
    let t_login_title = get_translation(lang(), "auth.login_title");
    let t_login_subtitle = get_translation(lang(), "auth.login_subtitle");
    let t_email = get_translation(lang(), "auth.email");
    let t_password = get_translation(lang(), "auth.password");
    let t_logging_in = get_translation(lang(), "auth.logging_in");
    let t_login_button = get_translation(lang(), "auth.login_button");
    let t_forgot_password = get_translation(lang(), "auth.forgot_password");
    let t_no_account = get_translation(lang(), "auth.no_account");
    let t_create_account = get_translation(lang(), "auth.create_account");
    let t_login_success = get_translation(lang(), "auth.login_success");
    let t_parse_error = get_translation(lang(), "errors.parse_error");
    let t_network_error = get_translation(lang(), "errors.network_error");
    let t_unknown_error = get_translation(lang(), "errors.unknown_error");
    let t_login_error = get_translation(lang(), "errors.login_error");

    rsx! {
        // Logo del proyecto
        div { class: "login-logo-container",
            img {
                src: "{LOGO_SVG}",
                alt: "Kairos Logo",
                class: "login-logo"
            }
        }

        crate::components::common::Card {
            title: Some(t_login_title.clone()),
            subtitle: Some(t_login_subtitle.clone()),
            
            { if let Some((k, msg)) = notice() { 
                rsx!(NotificationBanner { 
                    kind: k.clone(), 
                    message: msg.clone(), 
                    on_close: move |_| notice.set(None) 
                }) 
            } else { 
                rsx!(div {}) 
            } }
            
            form { 
                class: "login-form",
                onsubmit: move |e| {
                    e.prevent_default();

                    // Capturar valores antes de la tarea async
                    let email_val = email();
                    let password_val = password();
                    let success_msg = t_login_success.clone();
                    let parse_error_msg = t_parse_error.clone();
                    let login_error_msg = t_login_error.clone();
                    let network_error_msg = t_network_error.clone();
                    let unknown_error_msg = t_unknown_error.clone();

                    let mut loading = form_state.loading;
                    let mut error_msg = form_state.error_msg;

                    let on_success = on_success;
                    let on_error = on_error;
                    let mut notice = notice;

                    // Usar spawn de Dioxus en lugar de spawn_local
                    spawn(async move {
                        let url = crate::services::api_url("/auth/login");
                        let payload = serde_json::json!({
                            "email": email_val,
                            "password": password_val
                        });
                        
                        match submit_auth_request(&url, payload, loading, error_msg).await {
                            Ok(response) => {
                                if response.ok() {
                                    if let Ok(token_response) = response.json::<serde_json::Value>().await {
                                        web_sys::console::log_1(&"🔍 DEBUG: Token response recibido".into());
                                        web_sys::console::log_1(&format!("🔍 DEBUG: Token response: {:?}", token_response).into());
                                        
                                        let token_opt = token_response
                                            .get("accessToken").and_then(|t| t.as_str())
                                            .or_else(|| token_response.get("access_token").and_then(|t| t.as_str()));
                                        if let Some(token) = token_opt {
                                            web_sys::console::log_1(&"🔍 DEBUG: Token encontrado, guardando en localStorage".into());
                                            // Guardar access token (usando servicio centralizado)
                                            crate::services::set_token(Some(token.to_string()));
                                            web_sys::console::log_1(&"✅ DEBUG: Token guardado via services::set_token".into());

                                            // Guardar refresh token si existe
                                            if let Some(window) = window() {
                                                if let Ok(Some(storage)) = window.local_storage() {
                                                    if let Some(refresh) = token_response.get("refreshToken").and_then(|t| t.as_str())
                                                        .or_else(|| token_response.get("refresh_token").and_then(|t| t.as_str())) {
                                                        if !refresh.is_empty() {
                                                            let _ = storage.set_item("refresh_token", refresh);
                                                            web_sys::console::log_1(&"✅ DEBUG: Refresh token guardado".into());
                                                        }
                                                    }
                                                }
                                            }

                                            // Obtener rol del token response o del JWT - corregido para evitar error de lifetime
                                            let user_role = if let Some(role) = token_response.get("role").and_then(|r| r.as_str()) {
                                                role.to_string()
                                            } else if let Some(role) = crate::services::get_role_from_token() {
                                                role
                                            } else {
                                                "producer".to_string()
                                            };
                                            
                                            web_sys::console::log_1(&format!("🔍 DEBUG: Rol detectado: {}", user_role).into());

                                            loading.set(false);
                                            
                                            // Establecer flash message para la próxima página
                                            crate::services::set_flash("success", &success_msg);
                                            
                                            web_sys::console::log_1(&format!("🔍 DEBUG: Rol detectado para redirección: {}", user_role).into());
                                            
                                            if let Some(cb) = &on_success {
                                                cb.call(());
                                            }
                                            
                                            web_sys::console::log_1(&"🚀 DEBUG: Ejecutando auth_redirect()".into());
                                            
                                            // Redireccionar según el rol usando replace para evitar errores
                                            let dashboard_route = match user_role.as_str() {
                                                "admin" => crate::Route::DashboardAdminPage {},
                                                "producer" => crate::Route::DashboardProducerPage {},
                                                "consumer" => crate::Route::DashboardConsumerPage {},
                                                "transporter" => crate::Route::DashboardTransporterPage {},
                                                _ => crate::Route::DashboardProducerPage {},
                                            };
                                            
                                            // Usar replace directamente (más estable en 0.7.0-rc.0)
                                            web_sys::console::log_1(&"🔄 Intentando navegación con replace...".into());
                                            navigate.replace(dashboard_route);
                                            web_sys::console::log_1(&"✅ DEBUG: Navegación completada".into());
                                            
                                            web_sys::console::log_1(&"✅ DEBUG: auth_redirect() completado".into());
                                        } else {
                                            loading.set(false);
                                            let msg = parse_error_msg.clone();
                                            error_msg.set(msg.clone());
                                            notice.set(Some((NotificationKind::Error, msg.clone())));
                                            if let Some(cb) = &on_error { cb.call(msg); }
                                        }
                                    } else {
                                        loading.set(false);
                                        let msg = parse_error_msg.clone();
                                        error_msg.set(msg.clone());
                                        notice.set(Some((NotificationKind::Error, msg.clone())));
                                        if let Some(cb) = &on_error { cb.call(msg); }
                                    }
                                } else {
                                    loading.set(false);
                                    let txt = response.text().await.unwrap_or(unknown_error_msg.clone());
                                    let msg = if let Ok(val) = serde_json::from_str::<serde_json::Value>(&txt) { 
                                        val.get("error").and_then(|x| x.as_str()).unwrap_or(&login_error_msg).to_string() 
                                    } else { 
                                        format!("Error: {}", txt) 
                                    };
                                    error_msg.set(msg.clone());
                                    notice.set(Some((NotificationKind::Error, msg.clone())));
                                    if let Some(cb) = &on_error { cb.call(msg); }
                                }
                            }
                            Err(e) => {
                                loading.set(false);
                                let msg = format!("{}: {}", network_error_msg, e);
                                error_msg.set(msg.clone());
                                notice.set(Some((NotificationKind::Error, msg.clone())));
                                if let Some(cb) = &on_error { cb.call(msg); }
                            }
                        }
                    });
                },

                div { class: "form-group",
                    label {
                        r#for: "email",
                        class: format!("form-label {}", if *email_touched.read() && !email_valid() { "error" } else { "" }),
                        {t_email.clone()}
                    }
                    div { class: "input-wrapper",
                        input {
                            id: "email",
                            class: format!("input {}",
                                if *email_touched.read() && !email_valid() { "input-error" }
                                else if *email_touched.read() && email_valid() && !email().is_empty() { "input-success" }
                                else { "" }
                            ),
                            r#type: "email",
                            value: email(),
                            placeholder: "usuario@ejemplo.com",
                            autocomplete: "email",
                            oninput: move |ev| {
                                email.set(ev.value());
                                email_touched.set(true);
                            },
                            onblur: move |_| email_touched.set(true),
                            required: true,
                            "aria-describedby": if *email_touched.read() && !email_valid() { "email-error" } else { "" },
                            "aria-invalid": if *email_touched.read() && !email_valid() { "true" } else { "false" }
                        }
                        {
                            if *email_touched.read() && !email_valid() && !email().is_empty() {
                                Some(rsx!(div { class: "input-icon input-icon-error", "⚠️" }))
                            } else if *email_touched.read() && email_valid() && !email().is_empty() {
                                Some(rsx!(div { class: "input-icon input-icon-success", "✓" }))
                            } else {
                                None
                            }
                        }
                    }
                    {
                        if *email_touched.read() && !email_valid() && !email().is_empty() {
                            Some(rsx!(div {
                                id: "email-error",
                                class: "field-error",
                                "Por favor ingresa un email válido"
                            }))
                        } else {
                            None
                        }
                    }
                }

                div { class: "form-group",
                    label {
                        r#for: "password",
                        class: format!("form-label {}", if *password_touched.read() && !password_valid() { "error" } else { "" }),
                        {t_password.clone()}
                    }
                    div { class: "input-wrapper password-wrapper",
                        input {
                            id: "password",
                            class: format!("input {}",
                                if *password_touched.read() && !password_valid() { "input-error" }
                                else if *password_touched.read() && password_valid() && !password().is_empty() { "input-success" }
                                else { "" }
                            ),
                            r#type: if *show_password.read() { "text" } else { "password" },
                            value: password(),
                            placeholder: "Ingresa tu contraseña",
                            autocomplete: "current-password",
                            oninput: move |ev| {
                                password.set(ev.value());
                                password_touched.set(true);
                            },
                            onblur: move |_| password_touched.set(true),
                            required: true,
                            "aria-describedby": if *password_touched.read() && !password_valid() { "password-error" } else { "" },
                            "aria-invalid": if *password_touched.read() && !password_valid() { "true" } else { "false" }
                        }
                        button {
                            class: "password-toggle",
                            r#type: "button",
                            onclick: move |_| {
                                let current = *show_password.read();
                                show_password.set(!current);
                            },
                            "aria-label": if *show_password.read() { "Ocultar contraseña" } else { "Mostrar contraseña" },
                            if *show_password.read() { "👁️" } else { "👁️‍🗨️" }
                        }
                        {
                            if *password_touched.read() && !password_valid() && !password().is_empty() {
                                Some(rsx!(div { class: "input-icon input-icon-error", "⚠️" }))
                            } else if *password_touched.read() && password_valid() && !password().is_empty() {
                                Some(rsx!(div { class: "input-icon input-icon-success", "✓" }))
                            } else {
                                None
                            }
                        }
                    }
                    {
                        if *password_touched.read() && !password_valid() && !password().is_empty() {
                            Some(rsx!(div {
                                id: "password-error",
                                class: "field-error",
                                "Por favor ingresa una contraseña"
                            }))
                        } else {
                            None
                        }
                    }
                }

                button {
                    class: format!("btn btn-primary {}",
                        if *form_state.loading.read() { "btn-loading" }
                        else if form_valid() { "action-feedback" }
                        else { "" }
                    ),
                    r#type: "submit",
                    disabled: *form_state.loading.read() || !form_valid(),
                    "aria-describedby": "login-button-help",
                    if *form_state.loading.read() {
                        "{t_logging_in.clone()}"
                    } else {
                        "{t_login_button.clone()}"
                    }
                }
                {
                    if !form_valid() && (*email_touched.read() || *password_touched.read()) {
                        Some(rsx!(div {
                            id: "login-button-help",
                            class: "button-help",
                            "Completa todos los campos correctamente para continuar"
                        }))
                    } else {
                        None
                    }
                }

                { if !form_state.error_msg.read().is_empty() {
                    rsx!(div { class: "error-message", {form_state.error_msg.read().clone()} })
                } else {
                    rsx!(div {})
                } }
            }

            div { class: "form-footer",
                a { 
                    href: "/reset-password", 
                    onclick: move |e| {
                        e.prevent_default();
                        navigate.push(crate::Route::ResetPasswordPage {});
                    },
                    {t_forgot_password.clone()}
                }
                p { 
                    {t_no_account.clone()}
                    " "
                    a { 
                        href: "/register", 
                        onclick: move |e| {
                            e.prevent_default();
                            navigate.push(crate::Route::RegisterPage {});
                        },
                        {t_create_account.clone()}
                    }
                }
            }
        }
    }
}