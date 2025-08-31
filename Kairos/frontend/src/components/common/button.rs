use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Success,
    Warning,
    Danger,
    Ghost,
    Outline,
}

#[derive(Clone, PartialEq)]
pub enum ButtonSize {
    Small,
    Medium,
    Large,
}

impl ButtonVariant {
    pub fn class(&self) -> &'static str {
        match self {
            ButtonVariant::Primary => "btn-primary",
            ButtonVariant::Secondary => "btn-secondary",
            ButtonVariant::Success => "btn-success",
            ButtonVariant::Warning => "btn-warning",
            ButtonVariant::Danger => "btn-danger",
            ButtonVariant::Ghost => "btn-ghost",
            ButtonVariant::Outline => "btn-outline",
        }
    }
}

impl ButtonSize {
    pub fn class(&self) -> &'static str {
        match self {
            ButtonSize::Small => "btn-sm",
            ButtonSize::Medium => "btn-md",
            ButtonSize::Large => "btn-lg",
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct ButtonProps {
    #[props(optional)]
    pub variant: Option<ButtonVariant>,
    #[props(optional)]
    pub size: Option<ButtonSize>,
    #[props(optional)]
    pub disabled: Option<bool>,
    #[props(optional)]
    pub loading: Option<bool>,
    #[props(optional)]
    pub onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional)]
    pub r#type: Option<String>,
    #[props(optional)]
    pub class: Option<String>,
    #[props(optional)]
    pub aria_label: Option<String>,
    #[props(optional)]
    pub title: Option<String>,
    #[props(optional)]
    pub icon: Option<String>,
    #[props(optional)]
    pub icon_position: Option<String>, // "left" or "right"
    children: Element,
}

#[component]
pub fn Button(props: ButtonProps) -> Element {
    let variant = props.variant.unwrap_or(ButtonVariant::Primary);
    let size = props.size.unwrap_or(ButtonSize::Medium);
    let disabled = props.disabled.unwrap_or(false);
    let loading = props.loading.unwrap_or(false);
    let icon_pos = props.icon_position.unwrap_or_else(|| "left".to_string());
    
    let mut class_list = vec!["btn", variant.class(), size.class()];
    
    if loading {
        class_list.push("btn-loading");
    }
    
    if disabled || loading {
        class_list.push("btn-disabled");
    }
    
    if let Some(custom_class) = &props.class {
        class_list.push(custom_class);
    }
    
    let class_str = class_list.join(" ");
    
    rsx! {
        button {
            class: "{class_str}",
            r#type: props.r#type.unwrap_or_else(|| "button".to_string()),
            disabled: disabled || loading,
            onclick: move |evt| {
                if !disabled && !loading {
                    if let Some(handler) = &props.onclick {
                        handler.call(evt);
                    }
                }
            },
            aria_label: props.aria_label,
            title: props.title,
            tabindex: if disabled { "-1" } else { "0" },
            
            { if loading { rsx!(
                span { class: "btn-spinner", "⟳" }
            ) } else { rsx!(div {}) } }
            
            { if let Some(icon) = &props.icon {
                if icon_pos == "left" { rsx!(
                    span { class: "btn-icon btn-icon-left", "{icon}" }
                ) } else { rsx!(div {}) }
            } else { rsx!(div {}) } }
            
            span { class: "btn-content", {props.children} }
            
            { if let Some(icon) = &props.icon {
                if icon_pos == "right" { rsx!(
                    span { class: "btn-icon btn-icon-right", "{icon}" }
                ) } else { rsx!(div {}) }
            } else { rsx!(div {}) } }
        }
    }
}

// Versiones de conveniencia para diferentes variantes
#[component]
pub fn PrimaryButton(
    #[props(optional)] disabled: Option<bool>,
    #[props(optional)] loading: Option<bool>,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional)] size: Option<ButtonSize>,
    #[props(optional)] class: Option<String>,
    #[props(optional)] aria_label: Option<String>,
    #[props(optional)] icon: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Primary,
            disabled,
            loading,
            onclick,
            size,
            class,
            aria_label,
            icon,
            {children}
        }
    }
}

#[component]
pub fn SecondaryButton(
    #[props(optional)] disabled: Option<bool>,
    #[props(optional)] loading: Option<bool>,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional)] size: Option<ButtonSize>,
    #[props(optional)] class: Option<String>,
    #[props(optional)] aria_label: Option<String>,
    #[props(optional)] icon: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Secondary,
            disabled,
            loading,
            onclick,
            size,
            class,
            aria_label,
            icon,
            {children}
        }
    }
}

#[component]
pub fn DangerButton(
    #[props(optional)] disabled: Option<bool>,
    #[props(optional)] loading: Option<bool>,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional)] size: Option<ButtonSize>,
    #[props(optional)] class: Option<String>,
    #[props(optional)] aria_label: Option<String>,
    #[props(optional)] icon: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Danger,
            disabled,
            loading,
            onclick,
            size,
            class,
            aria_label,
            icon,
            {children}
        }
    }
}

#[component]
pub fn GhostButton(
    #[props(optional)] disabled: Option<bool>,
    #[props(optional)] loading: Option<bool>,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional)] size: Option<ButtonSize>,
    #[props(optional)] class: Option<String>,
    #[props(optional)] aria_label: Option<String>,
    #[props(optional)] icon: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            disabled,
            loading,
            onclick,
            size,
            class,
            aria_label,
            icon,
            {children}
        }
    }
}
