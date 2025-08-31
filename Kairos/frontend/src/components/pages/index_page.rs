use dioxus::prelude::*;
use dioxus_router::hooks::use_navigator;

// Helper para obtener la ruta del dashboard según el rol
fn get_dashboard_route_by_role(role: &str) -> crate::Route {
    match role.to_ascii_lowercase().as_str() {
        "producer" => crate::Route::DashboardProducerPage {},
        "consumer" => crate::Route::DashboardConsumerPage {},
        "transporter" => crate::Route::DashboardTransporterPage {},
        "admin" => crate::Route::DashboardAdminPage {},
        _ => crate::Route::DashboardProducerPage {}, // fallback
    }
}

#[component]
pub fn Index() -> Element {
    // Redirigir a dashboard específico si ya hay sesión
    let navigate = use_navigator();
    use_effect(move || {
        let navigate = navigate;
        if let Some(role) = crate::services::get_role_from_token() {
            let dashboard_route = get_dashboard_route_by_role(&role);
            navigate.replace(dashboard_route);
        }
    });
    rsx! { crate::components::pages::LoginPage {} }
}
