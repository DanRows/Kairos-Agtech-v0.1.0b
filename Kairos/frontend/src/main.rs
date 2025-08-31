fn main() {
    // Configurar logging para el navegador
    console_log::init_with_level(log::Level::Info).expect("error initializing log");
    console_error_panic_hook::set_once();

    // Verificar assets en modo debug
    #[cfg(debug_assertions)]
    {
        use kairos_frontend::assets::debug_assets;
        debug_assets();
    }

    // Iniciar la aplicación Dioxus usando dioxus_web
    // Configuración optimizada para 0.7.0-rc.0
    dioxus_web::launch::launch(kairos_frontend::app, vec![], vec![]);
}