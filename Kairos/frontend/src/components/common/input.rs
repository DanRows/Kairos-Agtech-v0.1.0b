use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub enum InputVariant {
    Default,
    Success,
    Warning,
    Error,
}

#[derive(Clone, PartialEq)]
pub enum InputSize {
    Small,
    Medium,
    Large,
}

impl InputVariant {
    pub fn class(&self) -> &'static str {
        match self {
            InputVariant::Default => "input-default",
            InputVariant::Success => "input-success",
            InputVariant::Warning => "input-warning",
            InputVariant::Error => "input-error",
        }
    }
}

impl InputSize {
    pub fn class(&self) -> &'static str {
        match self {
            InputSize::Small => "input-sm",
            InputSize::Medium => "input-md",
            InputSize::Large => "input-lg",
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct InputProps {
    #[props(optional)]
    pub r#type: Option<String>,
    #[props(optional)]
    pub value: Option<String>,
    #[props(optional)]
    pub placeholder: Option<String>,
    #[props(optional)]
    pub disabled: Option<bool>,
    #[props(optional)]
    pub required: Option<bool>,
    #[props(optional)]
    pub readonly: Option<bool>,
    #[props(optional)]
    pub variant: Option<InputVariant>,
    #[props(optional)]
    pub size: Option<InputSize>,
    #[props(optional)]
    pub class: Option<String>,
    #[props(optional)]
    pub id: Option<String>,
    #[props(optional)]
    pub name: Option<String>,
    #[props(optional)]
    pub aria_label: Option<String>,
    #[props(optional)]
    pub aria_describedby: Option<String>,
    #[props(optional)]
    pub oninput: Option<EventHandler<FormEvent>>,
    #[props(optional)]
    pub onfocus: Option<EventHandler<FocusEvent>>,
    #[props(optional)]
    pub onblur: Option<EventHandler<FocusEvent>>,
    #[props(optional)]
    pub icon_left: Option<String>,
    #[props(optional)]
    pub icon_right: Option<String>,
    #[props(optional)]
    pub min: Option<String>,
    #[props(optional)]
    pub max: Option<String>,
    #[props(optional)]
    pub step: Option<String>,
    #[props(optional)]
    pub maxlength: Option<i32>,
    #[props(optional)]
    pub autocomplete: Option<String>,
}

#[component]
pub fn Input(props: InputProps) -> Element {
    let variant = props.variant.unwrap_or(InputVariant::Default);
    let size = props.size.unwrap_or(InputSize::Medium);
    let disabled = props.disabled.unwrap_or(false);
    let readonly = props.readonly.unwrap_or(false);
    let required = props.required.unwrap_or(false);
    
    let mut class_list = vec!["input", variant.class(), size.class()];
    
    if disabled {
        class_list.push("input-disabled");
    }
    
    if readonly {
        class_list.push("input-readonly");
    }
    
    if let Some(custom_class) = &props.class {
        class_list.push(custom_class);
    }
    
    let class_str = class_list.join(" ");
    let has_icons = props.icon_left.is_some() || props.icon_right.is_some();
    
    if has_icons {
        rsx! {
            div { class: "input-wrapper",
                { if let Some(icon) = &props.icon_left { rsx!(
                    span { class: "input-icon input-icon-left", "{icon}" }
                ) } else { rsx!(div {}) } }
                
                input {
                    class: "{class_str}",
                    r#type: props.r#type.unwrap_or_else(|| "text".to_string()),
                    value: props.value.unwrap_or_default(),
                    placeholder: props.placeholder,
                    disabled,
                    required,
                    readonly,
                    id: props.id,
                    name: props.name,
                    aria_label: props.aria_label,
                    aria_describedby: props.aria_describedby,
                    min: props.min,
                    max: props.max,
                    step: props.step,
                    maxlength: props.maxlength.map(|n| n.to_string()),
                    autocomplete: props.autocomplete,
                    oninput: move |evt| {
                        if let Some(handler) = &props.oninput {
                            handler.call(evt);
                        }
                    },
                    onfocus: move |evt| {
                        if let Some(handler) = &props.onfocus {
                            handler.call(evt);
                        }
                    },
                    onblur: move |evt| {
                        if let Some(handler) = &props.onblur {
                            handler.call(evt);
                        }
                    },
                }
                
                { if let Some(icon) = &props.icon_right { rsx!(
                    span { class: "input-icon input-icon-right", "{icon}" }
                ) } else { rsx!(div {}) } }
            }
        }
    } else {
        rsx! {
            input {
                class: "{class_str}",
                r#type: props.r#type.unwrap_or_else(|| "text".to_string()),
                value: props.value.unwrap_or_default(),
                placeholder: props.placeholder,
                disabled,
                required,
                readonly,
                id: props.id,
                name: props.name,
                aria_label: props.aria_label,
                aria_describedby: props.aria_describedby,
                min: props.min,
                max: props.max,
                step: props.step,
                maxlength: props.maxlength.map(|n| n.to_string()),
                autocomplete: props.autocomplete,
                oninput: move |evt| {
                    if let Some(handler) = &props.oninput {
                        handler.call(evt);
                    }
                },
                onfocus: move |evt| {
                    if let Some(handler) = &props.onfocus {
                        handler.call(evt);
                    }
                },
                onblur: move |evt| {
                    if let Some(handler) = &props.onblur {
                        handler.call(evt);
                    }
                },
            }
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct FormGroupProps {
    #[props(optional)]
    pub label: Option<String>,
    #[props(optional)]
    pub label_for: Option<String>,
    #[props(optional)]
    pub required: Option<bool>,
    #[props(optional)]
    pub error: Option<String>,
    #[props(optional)]
    pub help_text: Option<String>,
    #[props(optional)]
    pub class: Option<String>,
    children: Element,
}

#[component]
pub fn FormGroup(props: FormGroupProps) -> Element {
    let required = props.required.unwrap_or(false);
    let has_error = props.error.is_some();
    
    let mut class_list = vec!["form-group"];
    if has_error {
        class_list.push("form-group-error");
    }
    if let Some(custom_class) = &props.class {
        class_list.push(custom_class);
    }
    let class_str = class_list.join(" ");
    
    let help_id = props.label_for.as_ref().map(|id| format!("{}-help", id));
    let error_id = props.label_for.as_ref().map(|id| format!("{}-error", id));
    
    rsx! {
        div { class: "{class_str}",
            { if let Some(label) = &props.label { rsx!(
                label {
                    r#for: props.label_for,
                    class: "form-label",
                    "{label}"
                    { if required { rsx!( span { class: "form-required", " *" } ) } else { rsx!(span {}) } }
                }
            ) } else { rsx!(div {}) } }
            
            {props.children}
            
            { if let Some(error) = &props.error { rsx!(
                div {
                    id: error_id.unwrap_or_default(),
                    class: "form-error",
                    role: "alert",
                    aria_live: "polite",
                    "{error}"
                }
            ) } else { rsx!(div {}) } }
            
            { if let Some(help) = &props.help_text { rsx!(
                div {
                    id: help_id.unwrap_or_default(),
                    class: "form-help",
                    "{help}"
                }
            ) } else { rsx!(div {}) } }
        }
    }
}

// Componentes de conveniencia
#[component]
pub fn TextInput(
    #[props(optional)] value: Option<String>,
    #[props(optional)] placeholder: Option<String>,
    #[props(optional)] disabled: Option<bool>,
    #[props(optional)] required: Option<bool>,
    #[props(optional)] variant: Option<InputVariant>,
    #[props(optional)] size: Option<InputSize>,
    #[props(optional)] class: Option<String>,
    #[props(optional)] id: Option<String>,
    #[props(optional)] name: Option<String>,
    #[props(optional)] aria_label: Option<String>,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional)] icon_left: Option<String>,
    #[props(optional)] icon_right: Option<String>,
    #[props(optional)] maxlength: Option<i32>,
) -> Element {
    rsx! {
        Input {
            r#type: "text",
            value,
            placeholder,
            disabled,
            required,
            variant,
            size,
            class,
            id,
            name,
            aria_label,
            oninput,
            icon_left,
            icon_right,
            maxlength,
        }
    }
}

#[component]
pub fn EmailInput(
    #[props(optional)] value: Option<String>,
    #[props(optional)] placeholder: Option<String>,
    #[props(optional)] disabled: Option<bool>,
    #[props(optional)] required: Option<bool>,
    #[props(optional)] variant: Option<InputVariant>,
    #[props(optional)] size: Option<InputSize>,
    #[props(optional)] class: Option<String>,
    #[props(optional)] id: Option<String>,
    #[props(optional)] name: Option<String>,
    #[props(optional)] aria_label: Option<String>,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
) -> Element {
    rsx! {
        Input {
            r#type: "email",
            value,
            placeholder,
            disabled,
            required,
            variant,
            size,
            class,
            id,
            name,
            aria_label,
            oninput,
            autocomplete: "email",
            icon_left: "📧",
        }
    }
}

#[component]
pub fn PasswordInput(
    #[props(optional)] value: Option<String>,
    #[props(optional)] placeholder: Option<String>,
    #[props(optional)] disabled: Option<bool>,
    #[props(optional)] required: Option<bool>,
    #[props(optional)] variant: Option<InputVariant>,
    #[props(optional)] size: Option<InputSize>,
    #[props(optional)] class: Option<String>,
    #[props(optional)] id: Option<String>,
    #[props(optional)] name: Option<String>,
    #[props(optional)] aria_label: Option<String>,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
) -> Element {
    rsx! {
        Input {
            r#type: "password",
            value,
            placeholder,
            disabled,
            required,
            variant,
            size,
            class,
            id,
            name,
            aria_label,
            oninput,
            autocomplete: "current-password",
            icon_left: "🔒",
        }
    }
}

#[component]
pub fn NumberInput(
    #[props(optional)] value: Option<String>,
    #[props(optional)] placeholder: Option<String>,
    #[props(optional)] disabled: Option<bool>,
    #[props(optional)] required: Option<bool>,
    #[props(optional)] variant: Option<InputVariant>,
    #[props(optional)] size: Option<InputSize>,
    #[props(optional)] class: Option<String>,
    #[props(optional)] id: Option<String>,
    #[props(optional)] name: Option<String>,
    #[props(optional)] aria_label: Option<String>,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional)] min: Option<String>,
    #[props(optional)] max: Option<String>,
    #[props(optional)] step: Option<String>,
) -> Element {
    rsx! {
        Input {
            r#type: "number",
            value,
            placeholder,
            disabled,
            required,
            variant,
            size,
            class,
            id,
            name,
            aria_label,
            oninput,
            min,
            max,
            step,
        }
    }
}
