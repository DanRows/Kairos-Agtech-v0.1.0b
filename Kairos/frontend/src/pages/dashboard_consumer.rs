use dioxus::prelude::*;
use crate::components::common::{Card, DataTable, Pagination, PaginationState, SkeletonLines, NotificationBanner, NotificationKind, use_toaster, ToastKind, EmptyState, Spinner, MainContextualMenu};
use crate::hooks::use_i18n;
use crate::i18n::translations::get_translation;

#[component]
pub fn DashboardConsumer() -> Element {
    let headers = vec!["Compra".to_string(), "Estado".to_string(), "Creada".to_string()];
    let rows: Signal<Vec<Vec<String>>> = use_signal(Vec::new);
    let loading: Signal<bool> = use_signal(|| false);
    let error: Signal<Option<String>> = use_signal(|| None);
    let mut page = use_signal(|| 0usize);
    let mut per_page = use_signal(|| 10usize);
    let mut total = use_signal(|| 0usize);
    let mut search = use_signal(String::new);
    let version: Signal<u32> = use_signal(|| 0);
    let lang = use_i18n();
    let t_dash = get_translation(lang(), "dashboard.consumer");
    let t_new = get_translation(lang(), "actions.new");
    let t_mine = get_translation(lang(), "actions.mine");
    let _t_refresh = get_translation(lang(), "actions.refresh");
    let t_search = get_translation(lang(), "actions.search");
    let t_clear = get_translation(lang(), "filters.clear");
    let t_summary = get_translation(lang(), "common.summary");
    let t_empty_title = get_translation(lang(), "empty.purchases.title");
    let t_empty_sub = get_translation(lang(), "empty.purchases.subtitle");
    let t_total = get_translation(lang(), "common.total");
    let toaster = use_toaster();

    use_effect(move || {
        let mut loading = loading;
        let mut rows = rows;
        let mut error = error;
        let page = page();
        let per = per_page();
        let query = search();
        let _v = version();
        wasm_bindgen_futures::spawn_local(async move {
            loading.set(true);
            error.set(None);
            let mut path = format!("/purchases/mine?page={}&per_page={}", page + 1, per);
            if !query.is_empty() { path.push_str(&format!("&search={}", js_sys::encode_uri_component(&query))); }
            match crate::services::fetch_with_auth("GET", &path, None).await {
                Ok(resp) if resp.status() == 200 => {
                    if let Ok(v) = resp.json::<serde_json::Value>().await {
                        let arr = v.get("purchases").and_then(|x| x.as_array()).cloned().unwrap_or_default();
                        total.set(arr.len());
                        let mapped: Vec<Vec<String>> = arr.into_iter().map(|_item| {
                            vec!["-".to_string(), "-".to_string(), "-".to_string()]
                        }).collect();
                        rows.set(mapped);
                        if !query.is_empty() { toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Info, message: "Filtros aplicados".to_string() }); }
                    }
                    loading.set(false);
                }
                Ok(resp) => { loading.set(false); error.set(Some(format!("/purchases/mine -> {}", resp.status()))); }
                Err(e) => { loading.set(false); error.set(Some(format!("Error de red: {}", e))); }
            }
        });
    });

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-4",
                h2 { class: "text-xl font-bold", {t_dash.clone()} }
                div { class: "flex gap-3 items-center",
                    // Botones principales de acción
                    a { href: "/purchases", class: "btn btn-primary", {t_new.clone()} }
                    a { href: "/purchases/mine", class: "btn btn-secondary", {t_mine.clone()} }

                    // Menú contextual principal con todas las opciones
                    MainContextualMenu {}

                    // Indicador de carga
                    { if loading() { rsx!( Spinner {} ) } else { rsx!(div {}) } }
                }
            }
            // Filtros y acciones
            div { class: "flex items-center gap-3 mb-4 flex-wrap",
                input { class: "input", placeholder: "{t_search}", value: "{search()}", oninput: move |ev| { search.set(ev.value()); page.set(0); }, style: "max-width:280px;" }
                select { class: "input", value: "{per_page()}", oninput: move |ev| if let Ok(v) = ev.value().parse::<usize>() { per_page.set(v); page.set(0); }, style: "max-width:140px;",
                    option { value: "10", "10 / pág" }
                    option { value: "20", "20 / pág" }
                    option { value: "50", "50 / pág" }
                }
                button { class: "btn btn-ghost", onclick: move |_| { search.set(String::new()); page.set(0); }, {t_clear.clone()} }
            }

            div { class: "grid grid-3",
                Card { title: Some(t_mine), subtitle: Some(t_summary),
                    div { class: "card-body",
                        { if loading() {
                            rsx!( SkeletonLines { lines: 6 } )
                        } else if rows().is_empty() {
                            rsx!( EmptyState { icon: Some("🛒".to_string()), title: t_empty_title, subtitle: Some(t_empty_sub), cta: Some(rsx!( a { href: "/purchases", class: "btn btn-primary", {t_new.clone()} } )) } )
                        } else {
                            rsx!( DataTable { headers: headers.clone(), rows: rows() } )
                        } }
                        div { class: "flex items-center justify-between mt-2",
                            span { class: "text-sm text-gray-500", {format!("{}: {}", t_total, total())} }
                            Pagination { state: PaginationState { page: page(), per_page: per_page(), total: total() }, on_change: move |s: PaginationState| { page.set(s.page); } }
                        }
                        { if let Some(err) = error() { rsx!( NotificationBanner { kind: NotificationKind::Error, message: err } ) } else { rsx!(div {}) } }
                    }
                }
                Card { title: Some("Reseñas".to_string()), subtitle: Some("Tus evaluaciones".to_string()),
                    div { class: "card-body",
                        a { href: "/reviews", class: "btn btn-link", "Gestionar Reseñas" }
                    }
                }
            }
        }
    }
}



