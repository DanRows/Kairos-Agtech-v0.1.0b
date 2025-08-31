use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ToastKind { Success, Error, Info }

#[derive(Clone, PartialEq)]
pub struct Toast { pub kind: ToastKind, pub message: String }

#[derive(Clone)]
pub struct ToasterHandle {
    pub push: Callback<Toast>,
}

pub fn use_toaster() -> ToasterHandle {
    use_context::<ToasterHandle>()
}

#[component]
pub fn Toaster(children: Element) -> Element {
    let mut items: Signal<Vec<Toast>> = use_signal(Vec::new);
    let handle = ToasterHandle { push: Callback::new(move |t: Toast| {
        let mut v = items();
        v.push(t);
        items.set(v);
    })};

    use_context_provider(|| handle.clone());

    rsx! {
        div { style: "position:fixed;top:16px;right:16px;z-index:9999;display:flex;flex-direction:column;gap:8px;",
            { items().iter().enumerate().map(|(idx,t)| rsx!(
                div { key: "toast-{idx}", class: "card",
                    style: "min-width:240px;box-shadow:var(--shadow-md);",
                    div { class: "card-body",
                        span { class: "badge {badge_class(t.kind)}", style: "margin-right:8px;", "{badge_text(t.kind)}" }
                        span { "{t.message}" }
                    }
                }
            )) }
        }
        {children}
    }
}

fn badge_text(k: ToastKind) -> &'static str { match k { ToastKind::Success => "OK", ToastKind::Error => "ERR", ToastKind::Info => "INFO" } }
fn badge_class(k: ToastKind) -> &'static str { match k { ToastKind::Success => "badge-success", ToastKind::Error => "badge-danger", ToastKind::Info => "badge-info" } }


