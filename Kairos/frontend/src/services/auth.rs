use web_sys::window;
use base64::Engine;

pub fn set_token(token: Option<String>) {
    if let Some(win) = window() {
        if let Ok(Some(storage)) = win.local_storage() {
            match token {
                Some(t) => { 
                    let _ = storage.set_item("auth_token", &t);
                    web_sys::console::log_1(&"✅ Token guardado exitosamente".into());
                },
                None => { 
                    let _ = storage.remove_item("auth_token");
                    web_sys::console::log_1(&"🗑️ Token removido".into());
                }
            }
        } else {
            web_sys::console::error_1(&"❌ Error: No se pudo acceder al localStorage".into());
        }
    } else {
        web_sys::console::error_1(&"❌ Error: No se pudo acceder a window".into());
    }
}

pub fn get_token() -> Option<String> {
    let token = window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("auth_token").ok().flatten());
    
    if token.is_some() {
        web_sys::console::log_1(&"🔍 Token recuperado del localStorage".into());
    } else {
        web_sys::console::log_1(&"⚠️ No se encontró token en localStorage".into());
    }
    
    token
}

pub fn get_role_from_token() -> Option<String> {
    // JWT es base64url: header.payload.signature
    if let Some(token) = get_token() {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() >= 2 {
            let payload = parts[1];
            web_sys::console::log_1(&format!("🔍 Decodificando payload JWT: {}...", &payload[..payload.len().min(20)]).into());
            
            // Intentar sin padding (URL_SAFE_NO_PAD) y con padding (URL_SAFE)
            let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(payload)
                .or_else(|_| {
                    web_sys::console::log_1(&"🔄 Reintentando decodificación con padding".into());
                    base64::engine::general_purpose::URL_SAFE.decode(payload)
                })
                .ok()?;
            
            let json_str = String::from_utf8(decoded).ok()?;
            web_sys::console::log_1(&format!("🔍 Payload decodificado: {}", json_str).into());
            
            let val: serde_json::Value = serde_json::from_str(&json_str).ok()?;
            
            // Buscar rol en diferentes campos posibles
            if let Some(r) = val.get("role").and_then(|v| v.as_str()) {
                web_sys::console::log_1(&format!("✅ Rol encontrado en 'role': {}", r).into());
                return Some(r.to_string());
            }
            if let Some(arr) = val.get("roles").and_then(|v| v.as_array()) {
                if let Some(first) = arr.get(0).and_then(|v| v.as_str()) {
                    web_sys::console::log_1(&format!("✅ Rol encontrado en 'roles': {}", first).into());
                    return Some(first.to_string());
                }
            }
            
            web_sys::console::warn_1(&"⚠️ No se encontró rol en el token JWT".into());
            web_sys::console::log_1(&format!("🔍 Campos disponibles en JWT: {:?}", val.as_object().map(|o| o.keys().collect::<Vec<_>>())).into());
        } else {
            web_sys::console::error_1(&"❌ Error: Token JWT malformado (no tiene 3 partes)".into());
        }
    } else {
        web_sys::console::warn_1(&"⚠️ No hay token disponible para extraer rol".into());
    }
    None
}

// Función para limpiar todos los datos de autenticación
pub fn clear_auth() {
    if let Some(win) = window() {
        if let Ok(Some(storage)) = win.local_storage() {
            let _ = storage.remove_item("auth_token");
            let _ = storage.remove_item("refresh_token");
            web_sys::console::log_1(&"🧹 Datos de autenticación limpiados".into());
        }
    }
}

// Función para verificar si el usuario está autenticado
pub fn is_authenticated() -> bool {
    get_token().is_some()
}

// Función de logout mejorada que maneja errores
pub async fn logout() -> Result<(), String> {
    use crate::services::api::fetch_with_auth;
    
    // Limpiar tokens locales primero
    clear_auth();
    
    // Intentar hacer logout en el backend (opcional, no crítico)
    match fetch_with_auth("POST", "/auth/logout", Some(serde_json::json!({"logout_all_devices": true}))).await {
        Ok(_) => {
            web_sys::console::log_1(&"✅ Logout exitoso en backend".into());
        },
        Err(e) => {
            // No es crítico si falla el logout en el backend
            web_sys::console::warn_1(&format!("⚠️ Logout en backend falló: {}", e).into());
        }
    }
    
    // Limpiar cualquier dato adicional de manera segura
    if let Some(win) = web_sys::window() {
        if let Ok(Some(storage)) = win.local_storage() {
            // Lista de claves a limpiar
            let keys_to_remove = [
                "auth_token",
                "refresh_token", 
                "user_role",
                "user_id",
                "last_login",
                "session_data"
            ];
            
            for key in &keys_to_remove {
                let _ = storage.remove_item(key);
            }
            
            web_sys::console::log_1(&"🧹 Datos de sesión limpiados completamente".into());
        } else {
            web_sys::console::warn_1(&"⚠️ No se pudo acceder al localStorage para limpieza".into());
        }
    } else {
        web_sys::console::warn_1(&"⚠️ No se pudo acceder a window para limpieza".into());
    }
    
    Ok(())
}

// Función para limpiar solo el token de acceso (mantener refresh)
pub fn clear_access_token() {
    if let Some(win) = window() {
        if let Ok(Some(storage)) = win.local_storage() {
            let _ = storage.remove_item("auth_token");
            web_sys::console::log_1(&"🗑️ Token de acceso removido".into());
        }
    }
}

// Función de logout directa que se puede usar sin hooks
pub fn logout_direct() {
    web_sys::console::log_1(&"🚀 Iniciando logout directo...".into());
    
    // Limpiar autenticación local inmediatamente
    clear_auth();
    
    // Limpiar datos adicionales
    if let Some(win) = web_sys::window() {
        if let Ok(Some(storage)) = win.local_storage() {
            let keys_to_remove = [
                "auth_token",
                "refresh_token",
                "user_role", 
                "user_id",
                "last_login",
                "session_data",
                "user_preferences",
                "last_activity"
            ];
            
            for key in &keys_to_remove {
                let _ = storage.remove_item(key);
            }
            
            web_sys::console::log_1(&"🧹 Datos de sesión limpiados completamente".into());
        }
    }
    
    // Redirección inmediata
    if let Some(win) = web_sys::window() {
        web_sys::console::log_1(&"🔄 Redirigiendo a login...".into());
        if let Err(e) = win.location().set_href("/login") {
            web_sys::console::error_1(&format!("❌ Error en redirección: {:?}", e).into());
            // Como último recurso, recargar la página
            let _ = win.location().reload();
        }
    }
}
