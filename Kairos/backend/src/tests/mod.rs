mod auth;
mod lots;
mod events;
mod public;

use actix_web::{test, App};
use diesel::r2d2::{ConnectionManager, Pool};
use diesel::PgConnection;
use dotenv::dotenv;
use std::env;

pub fn setup_test_app() -> (test::TestApp, Pool<ConnectionManager<PgConnection>>) {
    dotenv().ok();
    
    // Configurar base de datos de prueba
    let database_url = env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/kairos_test".to_string());
    
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = Pool::builder()
        .build(manager)
        .expect("Failed to create test pool");

    // Ejecutar migraciones
    let mut conn = pool.get().expect("Failed to get connection from pool");
    crate::database::run_migrations(&mut conn);

    // Configurar aplicación de prueba
    let app = test::init_service(
        App::new()
            .app_data(actix_web::web::Data::new(crate::config::AppConfig::from_env()))
            .app_data(actix_web::web::Data::new(pool.clone()))
            .configure(|c| {
                let cfg = crate::config::AppConfig::from_env();
                crate::routes::configure(c, &cfg);
            })
    );

    (app, pool)
}

pub fn cleanup_test_data(pool: &Pool<ConnectionManager<PgConnection>>) {
    let conn = pool.get().expect("Failed to get connection from pool");
    
    // Limpiar datos de prueba
    diesel::sql_query("TRUNCATE TABLE events, lots, producers CASCADE")
        .execute(&conn)
        .expect("Failed to clean test data");
} 