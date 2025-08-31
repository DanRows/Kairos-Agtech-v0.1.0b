// Módulos de services organizados
pub mod api;
pub mod auth;
pub mod blockchain;
pub mod storage;
pub mod types;

// Re-exports para mantener compatibilidad con código existente
pub use api::{api_url, fetch_with_auth, should_use_credentials};
pub use auth::{get_token, set_token, get_role_from_token, clear_auth, is_authenticated};
pub use storage::{set_flash, take_flash};
pub use types::{ApiError, ApiResponse};
