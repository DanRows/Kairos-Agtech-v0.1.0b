use dioxus::prelude::*;

#[derive(Props, PartialEq, Clone)]
pub struct CardProps {
    #[props(optional)]
    pub title: Option<String>,
    #[props(optional)]
    pub subtitle: Option<String>,
    pub children: Element,
}

#[component]
pub fn Card(props: CardProps) -> Element {
    rsx! {
        div { class: "card",
            {props.title.as_ref().map(|t| rsx!(h2 { class: "card-title", "{t}" }))}
            {props.subtitle.as_ref().map(|s| rsx!(p { class: "card-subtitle", "{s}" }))}
            div { class: "card-body", {props.children} }
        }
    }
}


