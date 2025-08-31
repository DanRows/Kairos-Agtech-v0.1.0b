use dioxus::prelude::*;

#[derive(Props, PartialEq, Clone)]
pub struct EmptyStateProps {
    #[props(optional)]
    pub icon: Option<String>,
    pub title: String,
    #[props(optional)]
    pub subtitle: Option<String>,
    #[props(optional)]
    pub cta: Option<Element>,
}

#[component]
pub fn EmptyState(props: EmptyStateProps) -> Element {
    rsx! {
        div { class: "empty",
            { props.icon.as_ref().map(|ic| rsx!( div { class: "empty-icon", span { "{ic}" } } )) }
            div { class: "empty-title", "{props.title}" }
            { props.subtitle.as_ref().map(|s| rsx!( div { class: "empty-subtitle", "{s}" } )) }
            { props.cta.as_ref().map(|c| rsx!( div { class: "mt-2", {c.clone()} } )) }
        }
    }
}


