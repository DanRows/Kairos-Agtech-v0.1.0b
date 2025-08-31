pub mod auth;
pub mod blockchain;
pub use blockchain::types::*;
pub mod config;
pub mod database;
pub mod errors;
pub mod handlers;
pub mod models;
pub mod routes;
pub mod schema;
pub mod metrics;
pub mod sql_trace;

use actix_web::{web, App, HttpServer};
use diesel::r2d2::{self, ConnectionManager, Pool};
use diesel::PgConnection;

pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

pub struct AppState {
    pub pool: DbPool,
    pub config: config::AppConfig,
    pub blockchain_service: Option<blockchain::services::BlockchainService>,
}

impl Clone for AppState {
    fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
            config: self.config.clone(),
            blockchain_service: None, // No clonamos el servicio blockchain
        }
    }
}



pub fn create_app_state(config: config::AppConfig) -> AppState {
    let manager = ConnectionManager::<PgConnection>::new(&config.database_url);
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool");

    // Inicializar servicio blockchain si está configurado
    let blockchain_service = match blockchain::config::BlockchainConfig::from_env().validate() {
        Ok(_) => {
            let bc_config = blockchain::config::BlockchainConfig::from_env();
            match blockchain::services::BlockchainService::new(bc_config) {
                Ok(service) => Some(service),
                Err(e) => {
                    tracing::warn!("Failed to initialize blockchain service: {}", e);
                    None
                }
            }
        }
        Err(e) => {
            tracing::info!("Blockchain not configured: {}", e);
            None
        }
    };

    AppState { pool, config, blockchain_service }
}

pub fn configure_app(app: &mut web::ServiceConfig, config: &config::AppConfig) {
    let state = web::Data::new(create_app_state(config.clone()));

    app.app_data(state.clone())
        .configure(|c| {
            routes::configure(c, config);
        });
}

pub async fn run(config: config::AppConfig) -> std::io::Result<()> {
    let db_pool = create_db_pool(&config.database_url);
    let server_port = config.server_port;

    // Inicializar servicio blockchain
    let blockchain_service = match blockchain::config::BlockchainConfig::from_env().validate() {
        Ok(_) => {
            let bc_config = blockchain::config::BlockchainConfig::from_env();
            match blockchain::services::BlockchainService::new(bc_config) {
                Ok(service) => Some(service),
                Err(e) => {
                    tracing::warn!("Failed to initialize blockchain service: {}", e);
                    None
                }
            }
        }
        Err(e) => {
            tracing::info!("Blockchain not configured: {}", e);
            None
        }
    };

    let app_state = web::Data::new(AppState {
        pool: db_pool,
        config: config.clone(),
        blockchain_service
    });

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .configure(|c| routes::configure(c, &config))
    })
    .bind(("127.0.0.1", server_port))?
    .run()
    .await
}

fn create_db_pool(database_url: &str) -> DbPool {
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    Pool::builder()
        .build(manager)
        .expect("Failed to create pool.")
} 