use dioxus::prelude::*;
use dioxus_router::hooks::use_navigator; // Agregar hook de navegación
use crate::components::common::Card;

#[component]
pub fn Dashboard() -> Element {
    let _navigate = use_navigator(); // Agregar hook de navegación (no usado por ahora)
    let me_text = use_signal(String::new);
    let role = crate::services::get_role_from_token();
    use_effect(move || {
        let mut me_text = me_text;
        wasm_bindgen_futures::spawn_local(async move {
            let resp = crate::services::fetch_with_auth("GET", "/auth/me", None).await;
            match resp {
                Ok(r) if r.status() == 200 => {
                    if let Ok(txt) = r.text().await { me_text.set(txt); }
                }
                Ok(r) if r.status() == 404 => {
                    // Fallback temporal: mostrar estado simple si /auth/me no está disponible
                    me_text.set("autenticado".to_string());
                }
                Ok(r) => {
                    me_text.set(format!("/auth/me -> {}", r.status()));
                }
                Err(_) => me_text.set("No se pudo contactar con el backend".to_string()),
            }
        });
    });
    // Datos mockeados
    // TODO: Reemplazar mocks por datos reales desde /lots y /lots/{id}/events
    let lotes = [
        ("Lote 1", "En crecimiento"),
        ("Lote 2", "Listo para cosecha"),
    ];
    let eventos = [
        ("Riego aplicado", "Hace 2 días"),
        ("Fertilización", "Hace 5 días"),
    ];

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-4",
                h2 { class: "text-xl font-bold", "Bienvenido a tu Dashboard" }
                p { class: "text-sm text-gray-500", "Estado de sesión: {me_text()}" }
            }

            // Acción rápida por rol
            div { class: "my-4 flex gap-3 flex-wrap",
                { role.as_deref().map(|r| match r.to_ascii_lowercase().as_str() {
                    "producer" => rsx!{
                        a { href: "/lots", class: "btn btn-primary", "Mis Lotes" }
                    },
                    "transporter" => rsx!{
                        a { href: "/shipments", class: "btn btn-primary", "Mis Envíos" }
                    },
                    "consumer" => rsx!{
                        a { href: "/purchases", class: "btn btn-primary", "Nueva Compra" }
                        a { href: "/purchases/mine", class: "btn btn-secondary", "Mis Compras" }
                    },
                    "admin" => rsx!{
                        a { href: "/configs", class: "btn btn-primary", "Configs" }
                        a { href: "/reports", class: "btn btn-secondary", "Reportes" }
                        a { href: "/logs", class: "btn btn-ghost", "Logs" }
                    },
                    _ => rsx!{ span { } }
                }).unwrap_or(rsx!{ span { } }) }
            }

            div { class: "grid grid-3",
                { lotes.iter().map(|(nombre, estado)| rsx!(
                    Card { key: "{nombre}", title: Some(nombre.to_string()), subtitle: Some("Lote".to_string()),
                        div { class: "card-body",
                            p { class: "text-sm text-gray-500", "Estado: {estado}" }
                            a { href: "/lots", class: "btn btn-link", "Ver detalles" }
                        }
                    }
                )) }
                Card { title: Some("Eventos recientes".to_string()), subtitle: Some("Actividad de los últimos días".to_string()),
                    ul { class: "card-body",
                        { eventos.iter().map(|(desc, fecha)| rsx!(
                            li { class: "mb-2", "{desc} - {fecha}" }
                        )) }
                    }
                }
            }
        }
    }
} 