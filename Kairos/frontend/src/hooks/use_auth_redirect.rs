use dioxus_router::hooks::use_navigator;

pub fn use_auth_redirect() -> impl Fn(String) {
    let navigate = use_navigator();
    
    move |role: String| {
        let dashboard_route = match role.as_str() {
            "admin" => crate::Route::DashboardAdminPage {},
            "producer" => crate::Route::DashboardProducerPage {},
            "consumer" => crate::Route::DashboardConsumerPage {},
            "transporter" => crate::Route::DashboardTransporterPage {},
            _ => crate::Route::DashboardProducerPage {},
        };
        // Para 0.7.0, replace es más estable que push
        navigate.replace(dashboard_route);
    }
}
