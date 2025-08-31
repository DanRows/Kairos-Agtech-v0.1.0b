use dioxus::prelude::*;

#[derive(Props, PartialEq, Clone)]
pub struct ModalProps {
    pub title: String,
    pub open: bool,
    #[props(optional)]
    pub on_close: Option<EventHandler<()>>,
    pub children: Element,
    #[props(optional)]
    pub footer: Option<Element>,
}

#[component]
pub fn Modal(props: ModalProps) -> Element {
    if !props.open { return rsx!(div {}); }
    rsx! {
        div { class: "modal-overlay", onclick: move |_| if let Some(cb) = &props.on_close { cb.call(()); },
            div { class: "modal", onclick: move |e| e.stop_propagation(),
                div { class: "modal-header",
                    h3 { class: "modal-title", "{props.title}" }
                    button { class: "btn btn-ghost", onclick: move |_| if let Some(cb) = &props.on_close { cb.call(()); }, "✕" }
                }
                div { class: "modal-body", {props.children} }
                { props.footer.as_ref().map(|f| rsx!(div { class: "modal-footer", {f.clone()} })) }
            }
        }
    }
}


