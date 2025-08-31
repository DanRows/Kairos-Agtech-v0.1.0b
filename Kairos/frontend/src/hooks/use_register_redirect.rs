use dioxus::prelude::*;
use dioxus_router::hooks::use_navigator;

pub fn use_register_redirect() -> impl Fn() {
    let navigate = use_navigator();
    
    move || {
        // Usar use_effect para la redirección en lugar de spawn_local
        // Esto evita problemas de contexto en Dioxus 0.7.0-rc.0
        let navigate = navigate.clone();
        
        // Redirección inmediata al login después del registro exitoso
        navigate.replace(crate::Route::LoginPage {});
    }
}
