use dioxus::prelude::*;

#[derive(Props, PartialEq, Clone)]
pub struct SkeletonProps {
    #[props(optional)]
    pub height: Option<&'static str>,
    #[props(optional)]
    pub width: Option<&'static str>,
    #[props(optional)]
    pub rounded: Option<&'static str>,
}

#[component]
pub fn Skeleton(props: SkeletonProps) -> Element {
    let h = props.height.unwrap_or("1rem");
    let w = props.width.unwrap_or("100%");
    let r = props.rounded.unwrap_or("8px");
    rsx! {
        div { class: "skeleton", style: "height:{h};width:{w};border-radius:{r};" }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct SkeletonLinesProps {
    pub lines: usize,
}

#[component]
pub fn SkeletonLines(props: SkeletonLinesProps) -> Element {
    rsx! {
        div { class: "flex gap-2", style: "flex-direction:column;",
            { (0..props.lines).map(|i| rsx!(
                Skeleton { key: "line-{i}", height: Some("12px"), width: Some("100%"), rounded: Some("6px") }
            )) }
        }
    }
}


