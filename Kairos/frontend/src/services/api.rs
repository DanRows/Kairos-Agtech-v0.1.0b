use web_sys::window;
use gloo_net::http::Request;
use web_sys::RequestCredentials;

fn api_base() -> String {
    // Intenta leer desde localStorage o variable global inyectada
    if let Some(win) = window() {
        // 1) window["API_BASE_URL"]
        if let Ok(js_val) = js_sys::Reflect::get(&win, &wasm_bindgen::JsValue::from_str("API_BASE_URL")) {
            if let Some(s) = js_val.as_string() {
                if !s.is_empty() { return s; }
            }
        }
        // 2) localStorage
        if let Ok(Some(storage)) = win.local_storage() {
            if let Ok(Some(s)) = storage.get_item("API_BASE_URL") {
                if !s.is_empty() { return s; }
            }
        }
    }
    // Fallback
    "http://127.0.0.1:8080".to_string()
}

pub fn api_url(path: &str) -> String {
    let base = api_base();
    if path.starts_with('/') {
        format!("{}{}", base, path)
    } else {
        format!("{}/{}", base, path)
    }
}

pub fn should_use_credentials() -> bool {
    // Permite controlar si se envían cookies (cross-site credentials)
    // Lee primero window.USE_CREDENTIALS y luego localStorage['USE_CREDENTIALS']
    if let Some(win) = window() {
        if let Ok(js_val) = js_sys::Reflect::get(&win, &wasm_bindgen::JsValue::from_str("USE_CREDENTIALS")) {
            if let Some(s) = js_val.as_string() { return s == "1"; }
        }
        if let Ok(Some(storage)) = win.local_storage() {
            if let Ok(Some(s)) = storage.get_item("USE_CREDENTIALS") { return s == "1"; }
        }
    }
    false
}

pub async fn fetch_with_auth(method: &str, path: &str, body_json: Option<serde_json::Value>) -> Result<gloo_net::http::Response, gloo_net::Error> {
    use crate::services::auth::{get_token, set_token};
    
    let url = api_url(path);
    let mut builder = match method {
        "GET" => Request::get(&url),
        "POST" => Request::post(&url),
        "PUT" => Request::put(&url),
        "DELETE" => Request::delete(&url),
        _ => Request::get(&url),
    };
    builder = builder.header("Content-Type", "application/json");
    // Enviar cookies solo si está habilitado explícitamente
    if should_use_credentials() {
        builder = builder.credentials(RequestCredentials::Include);
    }
    if let Some(token) = get_token() {
        builder = builder.header("Authorization", &format!("Bearer {}", token));
    }
    // Debug opcional
    let debug_http = window().and_then(|w| w.local_storage().ok().flatten()).and_then(|s| s.get_item("DEBUG_HTTP").ok().flatten()).unwrap_or_default() == "1";
    if debug_http { web_sys::console::log_1(&format!("HTTP {} {}", method, &url).into()); }

    let resp = if let Some(ref json) = body_json {
        builder.json(&json).expect("build json body").send().await?
    } else {
        builder.send().await?
    };
    // Guardar último X-Request-Id y cURL aproximado si UI_DEV
    if let Some(win) = window() {
        if let Ok(Some(storage)) = win.local_storage() {
            if let Some(req_id) = resp.headers().get("x-request-id") {
                let _ = storage.set_item("DEV_LAST_REQUEST_ID", &req_id);
            }
            if storage.get_item("UI_DEV").ok().flatten().unwrap_or_default() == "1" {
                // Reconstrucción básica del cURL para inspección (no incluir Authorization por seguridad en dev compartido)
                let mut curl = format!("curl -i -X {} '{}' -H 'Content-Type: application/json'", method, url);
                if let Some(ref json) = body_json { curl.push_str(&format!(" -d '{}'", json)); }
                let _ = storage.set_item("DEV_LAST_CURL", &curl);
            }
        }
    }
    
    // Manejar respuesta 401 (no autorizado)
    if resp.status() == 401 {
        web_sys::console::log_1(&"🔄 Token expirado, intentando refresh...".into());
        
        // intentar refresh
        let stored_refresh = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item("refresh_token").ok().flatten())
            .unwrap_or_default();
            
        let refresh_url = api_url("/auth/refresh");
        let mut refresh_builder = gloo_net::http::Request::post(&refresh_url)
            .header("Content-Type", "application/json");
        if should_use_credentials() {
            refresh_builder = refresh_builder.credentials(RequestCredentials::Include);
        }
        
        let refresh_resp = if stored_refresh.is_empty() {
            // Modo cookie: petición sin body
            refresh_builder.send().await
        } else {
            // Modo body: enviar refresh del storage
            refresh_builder.json(&serde_json::json!({"refresh_token": stored_refresh}))
                .expect("build refresh").send().await
        };
        
        if let Ok(refresh_resp) = refresh_resp {
            if refresh_resp.status() == 200 {
                if let Ok(v) = refresh_resp.json::<serde_json::Value>().await {
                    let new_access = v.get("accessToken").and_then(|x| x.as_str()).or_else(|| v.get("access_token").and_then(|x| x.as_str()));
                    if let Some(tok) = new_access { 
                        set_token(Some(tok.to_string())); 
                        web_sys::console::log_1(&"✅ Token refrescado exitosamente".into());
                    }
                    if let Some(new_refresh) = v.get("refresh_token").and_then(|x| x.as_str()) {
                        if !new_refresh.is_empty() {
                            if let Some(win) = window() {
                                if let Ok(Some(storage)) = win.local_storage() {
                                    let _ = storage.set_item("refresh_token", new_refresh);
                                }
                            }
                        }
                    }
                    // reintentar una vez sin recursión: construir nueva request
                    let mut retry = match method {
                        "GET" => Request::get(&url),
                        "POST" => Request::post(&url),
                        "PUT" => Request::put(&url),
                        "DELETE" => Request::delete(&url),
                        _ => Request::get(&url),
                    };
                    retry = retry.header("Content-Type", "application/json");
                    if should_use_credentials() {
                        retry = retry.credentials(RequestCredentials::Include);
                    }
                    if let Some(token) = get_token() { 
                        retry = retry.header("Authorization", &format!("Bearer {}", token)); 
                    }
                    let resp2 = if let Some(ref json) = body_json { 
                        retry.json(&json).expect("build json body").send().await? 
                    } else { 
                        retry.send().await? 
                    };
                    return Ok(resp2);
                }
            }
        }
        
        // Falló el refresh: limpiar y redirigir a login
        web_sys::console::warn_1(&"⚠️ Refresh falló, limpiando autenticación".into());
        set_token(None);
        if let Some(win) = window() {
            if let Ok(Some(storage)) = win.local_storage() { 
                let _ = storage.remove_item("refresh_token"); 
            }
            // Usar callback de Router cuando esté disponible
            // Por ahora, usar location directa como fallback
            if let Ok(()) = win.location().set_href("/login") {
                web_sys::console::log_1(&"🔄 Redirigiendo a login...".into());
            }
        }
    }
    
    // Manejar respuesta 403 (acceso denegado)
    if resp.status() == 403 {
        web_sys::console::warn_1(&"🚫 Acceso denegado por RBAC".into());
        // Acceso denegado por RBAC: redirigir a página amigable
        if let Some(win) = window() {
            if let Ok(()) = win.location().set_href("/access-denied") {
                web_sys::console::log_1(&"🔄 Redirigiendo a página de acceso denegado...".into());
            }
        }
    }
    
    Ok(resp)
}
