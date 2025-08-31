pub mod login_page;
pub mod index_page;
pub mod register_page;
pub mod dashboard_pages;
pub mod auth_pages;
pub mod protected_routes;

pub use login_page::LoginPage;
pub use index_page::Index;
pub use register_page::RegisterPage;
pub use dashboard_pages::{
    DashboardProducerPage, DashboardConsumerPage,
    DashboardTransporterPage, DashboardAdminPage
};
pub use auth_pages::{VerifyEmailPage, ResetPasswordPage, AccessDeniedPage, DebugStatusPage};
pub use protected_routes::ProtectedRoutes;
