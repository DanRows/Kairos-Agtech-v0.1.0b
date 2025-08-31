use diesel::pg::PgConnection;
use diesel::r2d2::{self, ConnectionManager};
use std::env;
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};

pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub fn establish_connection() -> DbPool {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool")
} 

#[allow(dead_code)]
pub fn run_migrations(conn: &mut PgConnection) {
    conn.run_pending_migrations(MIGRATIONS).expect("Failed to run migrations");
}

// Compat: usado por tests de integración
#[allow(dead_code)]
pub fn ensure_migrations(pool: &DbPool) {
    if let Ok(mut conn) = pool.get() {
        use diesel_migrations::MigrationHarness;
        if let Err(e) = conn.run_pending_migrations(MIGRATIONS) {
            eprintln!("[ensure_migrations] warning: {:?}", e);
        }
    }
}