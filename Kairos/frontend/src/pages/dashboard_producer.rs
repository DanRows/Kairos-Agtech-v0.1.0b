use dioxus::prelude::*;
use crate::components::common::{Card, Pagination, PaginationState, SkeletonLines, NotificationBanner, NotificationKind, use_toaster, ToastKind, Modal, EmptyState, Spinner, MainContextualMenu};
use serde_json::json;
use crate::hooks::use_i18n;
use crate::i18n::translations::get_translation;
use crate::utils::format::format_date_short;

// Función eliminada - ahora usamos crate::utils::format::format_date_short

fn status_badge_class(status: &str) -> &'static str {
	match status {
		"Registered" => "badge-info",
		"InProgress" => "badge-warning",
		"Harvested" => "badge-success",
		"Completed" => "badge-success",
		"Cancelled" => "badge-danger",
		_ => "badge-info",
	}
}

#[component]
pub fn DashboardProducer() -> Element {
    #[derive(Clone)]
    struct LotRow { id: String, code: String, product: String, status: String, est_harvest: String }
    let rows: Signal<Vec<LotRow>> = use_signal(Vec::new);
    let loading = use_signal(|| true);
    let error: Signal<Option<String>> = use_signal(|| None);
    let mut page = use_signal(|| 0usize); // 0-based UI
    let mut per_page = use_signal(|| 10usize);
    let mut total = use_signal(|| 0usize);
    let mut search = use_signal(String::new);
    let mut status = use_signal(String::new);
    let toaster = use_toaster();
    let mut version = use_signal(|| 0u64);
    let mut create_open = use_signal(|| false);
    let mut create_product = use_signal(String::new);
    let mut create_quantity = use_signal(String::new);
    let mut create_unit = use_signal(|| "kg".to_string());
    let mut create_date = use_signal(String::new);
    let mut create_loading = use_signal(|| false);
    let lang = use_i18n();
    let mut edit_open = use_signal(|| false);
    let mut edit_id = use_signal(String::new);
    let mut edit_product = use_signal(String::new);
    let mut edit_unit = use_signal(|| "kg".to_string());
    let mut edit_status = use_signal(String::new);
    let mut edit_date = use_signal(String::new);
    let mut edit_loading = use_signal(|| false);
    let mut delete_open = use_signal(|| false);
    let mut delete_id = use_signal(String::new);
    let mut delete_loading = use_signal(|| false);

    // i18n labels
    let t_dash = get_translation(lang(), "dashboard.producer");
    let t_search_products = get_translation(lang(), "filters.search_products");
    let t_all_status = get_translation(lang(), "filters.all_status");
    let t_status_reg = get_translation(lang(), "status.Registered");
    let t_status_prog = get_translation(lang(), "status.InProgress");
    let t_status_harv = get_translation(lang(), "status.Harvested");
    let t_status_comp = get_translation(lang(), "status.Completed");
    let t_status_canc = get_translation(lang(), "status.Cancelled");
    let t_clear = get_translation(lang(), "filters.clear");
    let t_lots_title = get_translation(lang(), "lots.title");
    let t_summary = get_translation(lang(), "common.summary");
    let t_empty_title = get_translation(lang(), "empty.lots.title");
    let t_empty_sub = get_translation(lang(), "empty.lots.subtitle");
    let t_create_lot = get_translation(lang(), "lots.create");
    let t_col_code = get_translation(lang(), "lots.code");
    let t_col_product = get_translation(lang(), "lots.product");
    let t_col_status = get_translation(lang(), "lots.status");
    let t_col_est = get_translation(lang(), "lots.estimated_harvest");
    let t_actions = get_translation(lang(), "table.actions");
    let t_edit = get_translation(lang(), "actions.edit");
    let t_delete = get_translation(lang(), "actions.delete");
    let t_total = get_translation(lang(), "common.total");

    use_effect(move || {
        let mut loading = loading;
        let mut rows = rows;
        let mut error = error;
        let page = page();
        let per = per_page();
        let query = search();
        let status_val = status();
        let _v = version();
        wasm_bindgen_futures::spawn_local(async move {
            loading.set(true);
            error.set(None);
            // debounce ligero para cambios de filtros
            gloo_timers::future::TimeoutFuture::new(300).await;
            let mut path = format!("/lots?page={}&per_page={}", page + 1, per);
            if !query.is_empty() { path.push_str(&format!("&product_name={}", js_sys::encode_uri_component(&query))); }
            if !status_val.is_empty() { path.push_str(&format!("&status={}", status_val)); }
            match crate::services::fetch_with_auth("GET", &path, None).await {
                Ok(resp) if resp.status() == 200 => {
                    match resp.json::<serde_json::Value>().await {
                        Ok(v) => {
                            let data = v.get("data").and_then(|x| x.as_array()).cloned().unwrap_or_default();
                            let tot = v.get("total").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                            total.set(tot);
                            let mapped: Vec<LotRow> = data.into_iter().map(|item| {
                                let id = item.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
                                let code = item.get("lot_code").and_then(|x| x.as_str()).unwrap_or("-").to_string();
                                let product = item.get("product_name").and_then(|x| x.as_str()).unwrap_or("-").to_string();
                                let status = item.get("current_status").and_then(|x| x.as_str()).unwrap_or("-").to_string();
                                let est_harvest = item.get("estimated_harvest_date").and_then(|x| x.as_str()).map(|s| format_date_short(s, lang())).unwrap_or_default();
                                LotRow { id, code, product, status, est_harvest }
                            }).collect();
                            rows.set(mapped);
                            loading.set(false);
                            // opcional: toaster informativo cuando cambian filtros
                            if !query.is_empty() || !status_val.is_empty() { toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Info, message: get_translation(lang(), "toasts.filters_applied") }); }
                        }
                        Err(e) => { loading.set(false); error.set(Some(format!("Error parseando respuesta: {}", e))); }
                    }
                }
                Ok(resp) => { loading.set(false); error.set(Some(format!("/lots -> {}", resp.status()))); }
                Err(e) => { loading.set(false); error.set(Some(format!("Error de red: {}", e))); }
            }
        });
    });

    rsx! {
        div { class: "container",
            div { class: "flex items-center justify-between mb-4",
                h2 { class: "text-xl font-bold", {t_dash.clone()} }
                div { class: "flex gap-3 items-center",
                    // Botón principal de acción
                    button { class: "btn btn-primary", onclick: move |_| create_open.set(true), {t_create_lot.clone()} }

                    // Menú contextual principal con todas las opciones
                    MainContextualMenu {}

                    // Indicador de carga
                    { if loading() { rsx!( Spinner {} ) } else { rsx!(div {}) } }
                }
            }
            // Filtros
            div { class: "flex items-center gap-3 mb-4 flex-wrap",
                input { class: "input", placeholder: "{t_search_products}", value: "{search()}", oninput: move |ev| { search.set(ev.value()); page.set(0); }, style: "max-width:280px;" }
                select { class: "input", value: "{status()}", oninput: move |ev| { status.set(ev.value()); page.set(0); }, style: "max-width:200px;",
                    option { value: "", {t_all_status.clone()} }
                    option { value: "Registered", {t_status_reg.clone()} }
                    option { value: "InProgress", {t_status_prog.clone()} }
                    option { value: "Harvested", {t_status_harv.clone()} }
                    option { value: "Completed", {t_status_comp.clone()} }
                    option { value: "Cancelled", {t_status_canc.clone()} }
                }
                select { class: "input", value: "{per_page()}", oninput: move |ev| if let Ok(v) = ev.value().parse::<usize>() { per_page.set(v); page.set(0); }, style: "max-width:140px;",
                    option { value: "10", {format!("10 {}", get_translation(lang(), "common.per_page"))} }
                    option { value: "20", {format!("20 {}", get_translation(lang(), "common.per_page"))} }
                    option { value: "50", {format!("50 {}", get_translation(lang(), "common.per_page"))} }
                }
                button { class: "btn btn-ghost", onclick: move |_| { search.set(String::new()); status.set(String::new()); page.set(0); }, {t_clear.clone()} }
            }

            div { class: "grid grid-3",
                Card { title: Some(t_lots_title.clone()), subtitle: Some(t_summary.clone()),
                    div { class: "card-body",
                        { if loading() { rsx!( SkeletonLines { lines: 6 } ) } else if rows().is_empty() { rsx!(
                                EmptyState { icon: Some("🌱".to_string()), title: t_empty_title.clone(), subtitle: Some(t_empty_sub.clone()), cta: Some(rsx!( button { class: "btn btn-primary", onclick: move |_| create_open.set(true), {t_create_lot.clone()} } )) }
                            ) } else { rsx!(
                                div { class: "table-container",
                                    table { class: "table",
                                        thead { tr {
                                            th { {t_col_code.clone()} }
                                            th { {t_col_product.clone()} }
                                            th { {t_col_status.clone()} }
                                            th { {t_col_est.clone()} }
                                            th { {t_actions.clone()} }
                                        } }
                                        tbody {
                                                                        { rows().into_iter().map(|r| {
                                let id = r.id.clone();
                                let id_edit = id.clone();
                                let id_del = id.clone();
                                let code = r.code.clone();
                                let product = r.product.clone();
                                let product_edit = product.clone();
                                let status = r.status.clone();
                                let status_edit = status.clone();
                                let status_class = status_badge_class(&status);
                                let est = r.est_harvest.clone();
                                let est_edit = est.clone();
                                                rsx!(
                                                    tr { key: "{id}",
                                                        td { "{code}" }
                                                        td { "{product}" }
                                                        td { span { class: "badge {status_class}", "{status}" } }
                                                        td { "{est}" }
                                                        td {
                                                            button { class: "btn btn-ghost", onclick: move |_| {
                                                                edit_id.set(id_edit.clone());
                                                                edit_product.set(product_edit.clone());
                                                                edit_unit.set("kg".to_string());
                                                                edit_status.set(status_edit.clone());
                                                                edit_date.set(est_edit.clone());
                                                                edit_open.set(true);
                                                             }, {t_edit.clone()} }
                                                            button { class: "btn btn-danger", onclick: move |_| {
                                                                delete_id.set(id_del.clone());
                                                                delete_open.set(true);
                                                             }, {t_delete.clone()} }
                                                        }
                                                    }
                                                )
                                            }) }
                                        }
                                    }
                                }
                            ) } }
                        div { class: "flex items-center justify-between mt-2",
                            span { class: "text-sm text-gray-500", {format!("{}: {}", t_total, total())} }
                            Pagination { state: PaginationState { page: page(), per_page: per_page(), total: total() }, on_change: move |s: PaginationState| { page.set(s.page); } }
                        }
                        { if let Some(err) = error() { rsx!( NotificationBanner { kind: NotificationKind::Error, message: err } ) } else { rsx!(div {}) } }
                    }
                }
                Card { title: Some(get_translation(lang(), "nav.events")), subtitle: Some(get_translation(lang(), "events.recent")),
                    div { class: "card-body",
                        SkeletonLines { lines: 5 }
                    }
                }
                Card { title: Some(get_translation(lang(), "nav.reports")), subtitle: Some(get_translation(lang(), "reports.kpis")),
                    div { class: "card-body",
                        p { class: "text-sm text-gray-500", {get_translation(lang(), "reports.productive_indicators")} }
                    }
                }
            }
        }
        // Modal crear lote
        Modal { title: get_translation(lang(), "modals.create_lot"), open: create_open(), on_close: move |_| create_open.set(false),
            footer: Some(rsx!{
                button { class: "btn btn-ghost", onclick: move |_| create_open.set(false), {get_translation(lang(), "common.cancel")} }
                button { class: "btn btn-primary", disabled: create_loading(), onclick: move |_| {
                    create_loading.set(true);
                    let product = create_product();
                    let qty = create_quantity();
                    let unit = create_unit();
                    let date = create_date();
                    wasm_bindgen_futures::spawn_local(async move {
                        let body = json!({
                            "product_name": product,
                            "crop_type": "Other",
                            "estimated_quantity": qty.parse::<f64>().unwrap_or(0.0),
                            "unit_of_measure": unit,
                            "estimated_harvest_date": date,
                            "additional_description": serde_json::Value::Null,
                            "location_coordinates": serde_json::Value::Null
                        });
                        let resp = crate::services::fetch_with_auth("POST", "/lots", Some(body)).await;
                        match resp {
                            Ok(r) if r.status() == 201 => {
                                create_loading.set(false);
                                create_open.set(false);
                                // refrescar lista
                                page.set(0);
                                version.set(version() + 1);
                                toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Success, message: get_translation(lang(), "toasts.lot_created") });
                            }
                            Ok(r) => { create_loading.set(false); toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Error, message: format!("Error: {}", r.status()) }); }
                            Err(e) => { create_loading.set(false); toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Error, message: format!("{}: {}", get_translation(lang(), "errors.network_error"), e) }); }
                        }
                    });
                }, {get_translation(lang(), "common.create")} }
            }),
            div { class: "form-group",
                label { {get_translation(lang(), "common.product")} }
                input { class: "input", value: "{create_product()}", oninput: move |ev| create_product.set(ev.value()) }
            }
            div { class: "grid grid-2",
                div { class: "form-group",
                    label { {get_translation(lang(), "common.quantity")} }
                    input { class: "input", value: "{create_quantity()}", oninput: move |ev| create_quantity.set(ev.value()) }
                }
                div { class: "form-group",
                    label { {get_translation(lang(), "common.unit")} }
                    select { class: "input", value: "{create_unit()}", oninput: move |ev| create_unit.set(ev.value()),
                        option { value: "kg", {get_translation(lang(), "common.unit_kg")} }
                        option { value: "tn", {get_translation(lang(), "common.unit_tn")} }
                        option { value: "qq", {get_translation(lang(), "common.unit_qq")} }
                    }
                }
            }
            div { class: "form-group",
                label { {get_translation(lang(), "formats.date_harvest_iso")} }
                input { class: "input", placeholder: "{get_translation(lang(), \"formats.placeholder_date_iso\")}", value: "{create_date()}", oninput: move |ev| create_date.set(ev.value()) }
            }
        }
        // Modal editar lote
        Modal { title: get_translation(lang(), "modals.edit_lot"), open: edit_open(), on_close: move |_| edit_open.set(false),
            footer: Some(rsx!{
                button { class: "btn btn-ghost", onclick: move |_| edit_open.set(false), {get_translation(lang(), "common.cancel")} }
                button { class: "btn btn-primary", disabled: edit_loading(), onclick: move |_| {
                    edit_loading.set(true);
                    let id = edit_id();
                    let product = edit_product();
                    let unit = edit_unit();
                    let st = edit_status();
                    let date = edit_date();
                    wasm_bindgen_futures::spawn_local(async move {
                        let mut body = serde_json::Map::new();
                        if !product.is_empty() { body.insert("product_name".to_string(), json!(product)); }
                        if !unit.is_empty() { body.insert("unit_of_measure".to_string(), json!(unit)); }
                        if !st.is_empty() { body.insert("current_status".to_string(), json!(st)); }
                        if !date.is_empty() { body.insert("estimated_harvest_date".to_string(), json!(date)); }
                        let resp = crate::services::fetch_with_auth("PUT", &format!("/lots/{}", id), Some(serde_json::Value::Object(body))).await;
                        match resp {
                            Ok(r) if r.status() == 200 => {
                                edit_loading.set(false);
                                edit_open.set(false);
                                version.set(version() + 1);
                                toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Success, message: get_translation(lang(), "toasts.lot_updated") });
                            }
                            Ok(r) => { edit_loading.set(false); toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Error, message: format!("Error: {}", r.status()) }); }
                            Err(e) => { edit_loading.set(false); toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Error, message: format!("{}: {}", get_translation(lang(), "errors.network_error"), e) }); }
                        }
                    });
                }, {get_translation(lang(), "common.save")} }
            }),
            div { class: "form-group",
                label { {get_translation(lang(), "common.product")} }
                input { class: "input", value: "{edit_product()}", oninput: move |ev| edit_product.set(ev.value()) }
            }
            div { class: "grid grid-2",
                div { class: "form-group",
                    label { {get_translation(lang(), "common.unit")} }
                    select { class: "input", value: "{edit_unit()}", oninput: move |ev| edit_unit.set(ev.value()),
                        option { value: "kg", {get_translation(lang(), "common.unit_kg")} }
                        option { value: "tn", {get_translation(lang(), "common.unit_tn")} }
                        option { value: "qq", {get_translation(lang(), "common.unit_qq")} }
                    }
                }
                div { class: "form-group",
                    label { {get_translation(lang(), "common.status")} }
                    select { class: "input", value: "{edit_status()}", oninput: move |ev| edit_status.set(ev.value()),
                        option { value: "Registered", {get_translation(lang(), "status.Registered")} }
                        option { value: "InProgress", {get_translation(lang(), "status.InProgress")} }
                        option { value: "Harvested", {get_translation(lang(), "status.Harvested")} }
                        option { value: "Completed", {get_translation(lang(), "status.Completed")} }
                        option { value: "Cancelled", {get_translation(lang(), "status.Cancelled")} }
                    }
                }
            }
            div { class: "form-group",
                label { {get_translation(lang(), "formats.date_harvest_short")} }
                input { class: "input", placeholder: "{get_translation(lang(), \"formats.placeholder_date_short\")}", value: "{edit_date()}", oninput: move |ev| edit_date.set(ev.value()) }
            }
        }
        // Modal confirmar borrado
        Modal { title: get_translation(lang(), "modals.delete_lot"), open: delete_open(), on_close: move |_| delete_open.set(false),
            footer: Some(rsx!{
                button { class: "btn btn-ghost", onclick: move |_| delete_open.set(false), {get_translation(lang(), "common.cancel")} }
                button { class: "btn btn-danger", disabled: delete_loading(), onclick: move |_| {
                    delete_loading.set(true);
                    let id = delete_id();
                    wasm_bindgen_futures::spawn_local(async move {
                        let resp = crate::services::fetch_with_auth("DELETE", &format!("/lots/{}", id), None).await;
                        match resp {
                            Ok(r) if r.status() == 204 => {
                                delete_loading.set(false);
                                delete_open.set(false);
                                version.set(version() + 1);
                                toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Success, message: get_translation(lang(), "toasts.lot_deleted") });
                            }
                            Ok(r) => { delete_loading.set(false); toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Error, message: format!("Error: {}", r.status()) }); }
                            Err(e) => { delete_loading.set(false); toaster.push.call(crate::components::common::toaster::Toast { kind: ToastKind::Error, message: format!("{}: {}", get_translation(lang(), "errors.network_error"), e) }); }
                        }
                    });
                }, {get_translation(lang(), "actions.delete")} }
            }),
            div { class: "modal-body",
                p { {get_translation(lang(), "common.delete_confirm")} }
            }
        }
    }
}


