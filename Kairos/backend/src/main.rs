use actix_web::{web, App, HttpServer, middleware::{Logger, DefaultHeaders}};
use actix_cors::Cors;
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use dotenv::dotenv;
use std::env;
use kairos_backend::*;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    // Inicializar logging: formato según LOG_FORMAT
    let log_format = std::env::var("LOG_FORMAT").unwrap_or_else(|_| "text".to_string());
    if log_format == "json" {
        let _ = tracing_subscriber::fmt().json().try_init();
    } else {
        // Compatibilidad con env_logger y tracing
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
        let _ = tracing_subscriber::fmt::try_init();
    }

    let pool = database::establish_connection();

    // Ejecutar migraciones
    {
        let mut conn = pool.get().expect("Failed to get connection from pool");
        conn.run_pending_migrations(MIGRATIONS).expect("Failed to run migrations");
    }

    let host = env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("SERVER_PORT").unwrap_or_else(|_| "8080".to_string());
    let bind_address = format!("{}:{}", host, port);

    tracing::info!("🚀 Server starting on {}", bind_address);

    HttpServer::new(move || {
        let cors = if env::var("CORS_PERMISSIVE").unwrap_or_default() == "1" {
            // Modo permisivo para desarrollo
            Cors::permissive()
        } else {
            let origins = env::var("CORS_ORIGIN").unwrap_or_else(|_| {
                // Permitir puertos comunes de dev por defecto
                "http://127.0.0.1:8081,http://localhost:8081,http://127.0.0.1:8082,http://localhost:8082".to_string()
            });

            let mut cors = Cors::default()
                .allow_any_method()
                .allow_any_header()
                .max_age(3600);

            for origin in origins.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
                cors = cors.allowed_origin(origin);
            }
            // Si usamos cookie de refresh, permitir credenciales
            if env::var("ENABLE_REFRESH_COOKIE").unwrap_or_default() == "1" {
                cors.supports_credentials()
            } else {
                cors
            }
        };
        let enable_hsts = env::var("ENABLE_HSTS").unwrap_or_default() == "1";
        let _log_auth = env::var("LOG_AUTH_EVENTS").unwrap_or_default() == "1";
        let app_cfg = config::AppConfig::from_env();
        // Condicionar logger de Actix y middleware de request-id
        App::new()
            .wrap(
                if std::env::var("DEBUG_ROUTING").unwrap_or_default() == "1" {
                    Logger::new("%r %s %Dms request_id=%{X-Request-Id}i")
                } else { Logger::default() }
            )
            .wrap(cors)
            .wrap({
                let mut dh = DefaultHeaders::new()
                    .add(("X-Content-Type-Options", "nosniff"))
                    .add(("X-Frame-Options", "DENY"))
                    .add(("X-XSS-Protection", "1; mode=block"))
                    .add(("Referrer-Policy", "strict-origin-when-cross-origin"))
                    .add(("Content-Security-Policy", "default-src 'self'"));
                if enable_hsts {
                    dh = dh.add(("Strict-Transport-Security", "max-age=31536000; includeSubDomains"));
                }
                dh
            })
            // Exponer AppConfig para middlewares y handlers
            .app_data(web::Data::new(app_cfg.clone()))
            .app_data(web::Data::new(pool.clone()))
            // X-Request-Id y trazas de routing
            .wrap(crate::auth::middleware::RequestTracing)
            .configure(|c| routes::configure(c, &app_cfg))
            // Alias bajo /api para exponer las mismas rutas según especificación (/api/auth/*, etc.)
            .service(
                web::scope("/api")
                    .configure(|c| routes::configure(c, &app_cfg))
            )
    })
    .bind(&bind_address)?
    .run()
    .await
}

// Función configure_routes eliminada - no se usaba 