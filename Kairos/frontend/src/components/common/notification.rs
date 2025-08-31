use dioxus::prelude::*;

#[derive(PartialEq, Clone)]
pub enum NotificationKind {
    Success,
    Error,
    Info,
}

#[component]
pub fn NotificationBanner(
    kind: NotificationKind,
    message: String,
    #[props(optional)] on_close: Option<EventHandler<()>>,
    #[props(optional)] auto_close: Option<bool>
) -> Element {
    let auto_close = auto_close.unwrap_or(true);

    // Auto-close after 5 seconds for success messages
    let kind_clone = kind.clone();
    use_effect(move || {
        if auto_close && matches!(kind_clone, NotificationKind::Success) {
            spawn(async move {
                gloo_timers::future::TimeoutFuture::new(5000).await;
                if let Some(cb) = &on_close {
                    cb.call(());
                }
            });
        }
    });

    let (bg_class, icon, aria_label) = match kind {
        NotificationKind::Success => ("notice-success", "✅", "Notificación de éxito"),
        NotificationKind::Error => ("notice-error", "❌", "Notificación de error"),
        NotificationKind::Info => ("notice-info", "ℹ️", "Notificación informativa"),
    };

    rsx! {
        div {
            class: "notice {bg_class}",
            role: "alert",
            "aria-live": if matches!(kind, NotificationKind::Error) { "assertive" } else { "polite" },
            "aria-label": "{aria_label}",
            div { class: "notice-inner",
                div { class: "notice-icon",
                    "{icon}"
                }
                div { class: "notice-content",
                    span { class: "notice-text",
                        "{message}"
                    }
                }
                {
                    if let Some(_) = on_close {
                        Some(rsx!(button {
                            class: "notice-close",
                            onclick: move |_| {
                                if let Some(cb) = &on_close {
                                    cb.call(());
                                }
                            },
                            "aria-label": "Cerrar notificación",
                            type: "button",
                            "✕"
                        }))
                    } else {
                        None
                    }
                }
            }
        }
    }
}


