use crate::services::auth;

pub fn use_logout() -> impl Fn() {
    move || {
        // Ejecutar logout de manera asíncrona
        wasm_bindgen_futures::spawn_local(async move {
            web_sys::console::log_1(&"🚀 Iniciando proceso de logout...".into());
            
            // 1. Limpiar autenticación local primero
            auth::clear_auth();
            web_sys::console::log_1(&"✅ Autenticación local limpiada".into());
            
            // 2. Intentar logout en el backend (opcional)
            let _ = auth::logout().await;
            
            // 3. Limpieza adicional de datos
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
            
            // 4. Pequeña pausa para asegurar que todo se limpie
            gloo_timers::future::TimeoutFuture::new(100).await;
            
            // 5. Redirección simple y directa
            if let Some(win) = web_sys::window() {
                web_sys::console::log_1(&"🔄 Redirigiendo a login...".into());
                
                // Intentar redirección
                match win.location().set_href("/login") {
                    Ok(_) => {
                        web_sys::console::log_1(&"✅ Logout completado exitosamente".into());
                    },
                    Err(e) => {
                        web_sys::console::error_1(&format!("❌ Error en redirección: {:?}", e).into());
                        // Intentar recargar la página como último recurso
                        if let Err(reload_err) = win.location().reload() {
                            web_sys::console::error_1(&format!("❌ No se pudo recargar: {:?}", reload_err).into());
                        }
                    }
                }
            }
        });
    }
}
