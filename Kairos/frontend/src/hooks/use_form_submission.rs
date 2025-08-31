use dioxus::prelude::*;
use gloo_net::http::Request;
use web_sys::RequestCredentials;

pub struct FormSubmissionState {
    pub loading: Signal<bool>,
    pub error_msg: Signal<String>,
}

pub fn use_form_submission() -> FormSubmissionState {
    FormSubmissionState {
        loading: use_signal(|| false),
        error_msg: use_signal(String::new),
    }
}

pub async fn submit_auth_request(
    url: &str,
    payload: serde_json::Value,
    mut loading: Signal<bool>,
    mut error_msg: Signal<String>,
) -> Result<gloo_net::http::Response, String> {
    loading.set(true);
    error_msg.set(String::new());
    
    let mut builder = Request::post(url)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json");
    
    if crate::services::should_use_credentials() {
        builder = builder.credentials(RequestCredentials::Include);
    }
    
    let result = builder
        .body(payload.to_string())
        .map_err(|e| format!("Error de red: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Error de red: {}", e));
    
    loading.set(false);
    result
}
