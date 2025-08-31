use dioxus::prelude::*;
use dioxus_router::hooks::use_navigator;

use gloo_net::http::Request;
use web_sys::RequestCredentials;
use wasm_bindgen_futures::spawn_local;
use kairos_common::{RegisterProducerRequest, Language};
use crate::components::common::{NotificationBanner, NotificationKind};
use crate::hooks::{use_i18n, use_form_submission, submit_auth_request, use_register_redirect};
use crate::i18n::translations::get_translation;

#[component]
pub fn RegisterForm(
    #[props(optional)] on_success: Option<EventHandler<()>>,
    #[props(optional)] on_error: Option<EventHandler<String>>,
) -> Element {
    let mut full_name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut farm_name = use_signal(String::new);
    let mut phone = use_signal(String::new);
    let form_state = use_form_submission();
    let _navigate = use_navigator();
    let mut role = use_signal(|| "producer".to_string());
    let mut notice: Signal<Option<(NotificationKind, String)>> = use_signal(|| None);
    let lang = use_i18n();
    
    // Hook para redirección después del registro exitoso
    let redirect_to_login = use_register_redirect();
    
    // Estado para controlar la redirección
    let mut should_redirect = use_signal(|| false);

    // Efecto para manejar la redirección cuando should_redirect sea true
    use_effect(move || {
        if should_redirect() {
            // Redirección inmediata al login después del registro exitoso
            redirect_to_login();
        }
    });

    // Obtener traducciones
    let t_register_title = get_translation(lang(), "auth.register_title");
    let t_register_subtitle = get_translation(lang(), "auth.register_subtitle");
    let t_role = get_translation(lang(), "auth.role");
    let t_producer = get_translation(lang(), "auth.producer");
    let t_consumer = get_translation(lang(), "auth.consumer");
    let t_transporter = get_translation(lang(), "auth.transporter");
    let t_full_name = get_translation(lang(), "auth.full_name");
    let t_email = get_translation(lang(), "auth.email");
    let t_password = get_translation(lang(), "auth.password");
    let t_farm_name = get_translation(lang(), "auth.farm_name_optional");
    let t_phone = get_translation(lang(), "auth.phone_optional");
    let t_registering = get_translation(lang(), "auth.registering");
    let t_register_button = get_translation(lang(), "auth.register_button");
    let t_loading = get_translation(lang(), "common.loading");
    let t_register_success = get_translation(lang(), "auth.register_success");
    let t_parse_error = get_translation(lang(), "errors.parse_error");
    let t_network_error = get_translation(lang(), "errors.network_error");
    let t_register_error = get_translation(lang(), "errors.register_error");

    rsx! {
        crate::components::common::Card { title: Some(t_register_title.clone()), subtitle: Some(t_register_subtitle.clone()),
            div { class: "form-group",
                label { r#for: "role", {t_role.clone()} }
                select { id: "role", class: "input", value: role(), oninput: move |ev| role.set(ev.value()),
                    option { value: "producer", selected: role() == "producer", {t_producer.clone()} }
                    option { value: "consumer", selected: role() == "consumer", {t_consumer.clone()} }
                    option { value: "transporter", selected: role() == "transporter", {t_transporter.clone()} }
                }
            }
            { if let Some((k, msg)) = notice() { rsx!(NotificationBanner { kind: k.clone(), message: msg.clone(), on_close: move |_| notice.set(None) }) } else { rsx!(div {}) } }
            form { class: "register-form",
                onsubmit: move |e| {
                    e.prevent_default();
                    // Capturar valores antes de la tarea async
                    let req = RegisterProducerRequest {
                        full_name: full_name(),
                        email: email(),
                        password: password(),
                        farm_name: if farm_name().is_empty() { None } else { Some(farm_name()) },
                        phone: if phone().is_empty() { None } else { Some(phone()) },
                        language_preference: Some(Language::Spanish),
                    };
                    let role_val = role();
                    let success_msg = t_register_success.clone();
                    let parse_error_msg = t_parse_error.clone();
                    let network_error_msg = t_network_error.clone();
                    let register_error_msg = t_register_error.clone();
                    
                    let mut loading = form_state.loading;
                    let mut error_msg = form_state.error_msg;
                    let on_success = on_success;
                    let on_error = on_error;
                    let mut notice = notice;

                    spawn_local(async move {
                        let url = crate::services::api_url("/auth/register_as");
                        let payload = serde_json::json!({
                            "role": role_val,
                            "full_name": req.full_name,
                            "email": req.email,
                            "password": req.password,
                            "farm_name": req.farm_name,
                            "phone": req.phone,
                            "language_preference": req.language_preference,
                        });
                        
                        match submit_auth_request(&url, payload, loading, error_msg).await {
                            Ok(r) if r.status() == 201 || r.status() == 200 => {
                                // Guardar X-Request-Id y cURL para depuración si UI_DEV/DEBUG_HTTP están activos
                                if let Some(win) = web_sys::window() {
                                    if let Ok(Some(storage)) = win.local_storage() {
                                        if let Some(req_id) = r.headers().get("x-request-id") {
                                            let _ = storage.set_item("DEV_LAST_REQUEST_ID", &req_id);
                                        }
                                        if storage.get_item("UI_DEV").ok().flatten().unwrap_or_default() == "1" {
                                            let mut curl = format!("curl -i -X POST '{}' -H 'Content-Type: application/json'", url);
                                            let body = serde_json::json!({
                                                "role": role(),
                                                "full_name": req.full_name,
                                                "email": req.email,
                                                "password": req.password,
                                                "farm_name": req.farm_name,
                                                "phone": req.phone,
                                                "language_preference": req.language_preference,
                                            });
                                            curl.push_str(&format!(" -d '{}'", body));
                                            let _ = storage.set_item("DEV_LAST_CURL", &curl);
                                        }
                                        if storage.get_item("DEBUG_HTTP").ok().flatten().unwrap_or_default() == "1" {
                                            web_sys::console::log_1(&format!("HTTP POST {} -> {}", url, r.status()).into());
                                        }
                                    }
                                }
                                match r.json::<serde_json::Value>().await {
                                    Ok(_v) => {
                                        // NO guardar tokens del registro - forzar login manual
                                        // Limpiar cualquier token previo para evitar confusión
                                        if let Some(win) = web_sys::window() {
                                            if let Ok(Some(storage)) = win.local_storage() {
                                                let _ = storage.remove_item("auth_token");
                                                let _ = storage.remove_item("refresh_token");
                                            }
                                        }
                                        
                                        loading.set(false);
                                        crate::services::set_flash("success", &success_msg);
                                        notice.set(Some((NotificationKind::Success, success_msg.clone())));
                                        if let Some(cb) = &on_success { cb.call(()); }
                                        
                                        // Marcar para redirección después de mostrar el mensaje
                                        should_redirect.set(true);
                                    }
                                    Err(e) => {
                                        loading.set(false);
                                        let msg = format!("{}: {}", parse_error_msg, e);
                                        error_msg.set(msg.clone());
                                        notice.set(Some((NotificationKind::Error, msg.clone())));
                                        if let Some(cb) = &on_error { cb.call(msg); }
                                    }
                                }
                            }
                            Ok(r) => {
                                let txt = r.text().await.unwrap_or_else(|_| register_error_msg.clone());
                                // Si el endpoint no existe (routing), intentamos fallback a /auth/register solo para producer
                                if r.status() == 404 && role_val == "producer" {
                                    let url2 = crate::services::api_url("/auth/register");
                                    let mut b2 = Request::post(&url2)
                                        .header("Content-Type", "application/json")
                                        .header("Accept", "application/json");
                                    if crate::services::should_use_credentials() { b2 = b2.credentials(RequestCredentials::Include); }
                                    let resp2 = b2
                                        .json(&serde_json::json!({
                                            "full_name": req.full_name,
                                            "email": req.email,
                                            "password": req.password,
                                            "farm_name": req.farm_name,
                                            "phone": req.phone,
                                            "language_preference": req.language_preference,
                                        }))
                                        .expect("request build")
                                        .send()
                                        .await;
                                    if let Ok(rr) = resp2 {
                                        if rr.status() == 201 || rr.status() == 200 {
                                            if let Ok(_v) = rr.json::<serde_json::Value>().await {
                                                // NO guardar tokens del registro - forzar login manual
                                                // Limpiar cualquier token previo para evitar confusión
                                                if let Some(win) = web_sys::window() {
                                                    if let Ok(Some(storage)) = win.local_storage() {
                                                        let _ = storage.remove_item("auth_token");
                                                        let _ = storage.remove_item("refresh_token");
                                                    }
                                                }
                                                
                                                crate::services::set_flash("success", &success_msg);
                                                notice.set(Some((NotificationKind::Success, success_msg.clone())));
                                                if let Some(cb) = &on_success { cb.call(()); }
                                                
                                                // Marcar para redirección después de mostrar el mensaje
                                                should_redirect.set(true);
                                                return;
                                            }
                                        }
                                    }
                                }
                                let msg = if let Ok(val) = serde_json::from_str::<serde_json::Value>(&txt) { val.get("error").and_then(|x| x.as_str()).unwrap_or(&register_error_msg).to_string() } else { format!("Error: {}", txt) };
                                error_msg.set(msg.clone());
                                notice.set(Some((NotificationKind::Error, msg.clone())));
                                if let Some(cb) = &on_error { cb.call(msg); }
                            }
                            Err(e) => {
                                let msg = format!("{}: {}", network_error_msg, e);
                                error_msg.set(msg.clone());
                                notice.set(Some((NotificationKind::Error, msg.clone())));
                                if let Some(cb) = &on_error { cb.call(msg); }
                            }
                        }
                    });
                },

                div { class: "form-group",
                    label { r#for: "full_name", {t_full_name.clone()} }
                    input { class: "input", id: "full_name", oninput: move |ev| full_name.set(ev.value()), required: true }
                }

                div { class: "form-group",
                    label { r#for: "email", {t_email.clone()} }
                    input { class: "input", r#type: "email", id: "email", oninput: move |ev| email.set(ev.value()), required: true }
                }

                div { class: "form-group",
                    label { r#for: "password", {t_password.clone()} }
                    input { class: "input", r#type: "password", id: "password", oninput: move |ev| password.set(ev.value()), required: true }
                }

                div { class: "form-group",
                    label { r#for: "farm_name", {t_farm_name.clone()} }
                    input { class: "input", id: "farm_name", oninput: move |ev| farm_name.set(ev.value()) }
                }

                div { class: "form-group",
                    label { r#for: "phone", {t_phone.clone()} }
                    input { class: "input", id: "phone", oninput: move |ev| phone.set(ev.value()) }
                }

                button { class: "btn btn-primary", r#type: "submit", disabled: (form_state.loading)(),
                    { if (form_state.loading)() { rsx!(span { {t_registering.clone()} }) } else { rsx!({t_register_button.clone()}) } }
                }
            }
            { if (form_state.loading)() { rsx!(div { class: "success", {t_loading.clone()} }) } else { rsx!("") } }
            { if !(form_state.error_msg)().is_empty() { rsx!(div { class: "error", {(form_state.error_msg)()} }) } else { rsx!("") } }
        }
    }
}


