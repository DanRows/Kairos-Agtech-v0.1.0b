use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub enum SelectVariant {
    Default,
    Success,
    Warning,
    Error,
}

#[derive(Clone, PartialEq)]
pub enum SelectSize {
    Small,
    Medium,
    Large,
}

impl SelectVariant {
    pub fn class(&self) -> &'static str {
        match self {
            SelectVariant::Default => "select-default",
            SelectVariant::Success => "select-success",
            SelectVariant::Warning => "select-warning",
            SelectVariant::Error => "select-error",
        }
    }
}

impl SelectSize {
    pub fn class(&self) -> &'static str {
        match self {
            SelectSize::Small => "select-sm",
            SelectSize::Medium => "select-md",
            SelectSize::Large => "select-lg",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(value: &str, label: &str) -> Self {
        Self {
            value: value.to_string(),
            label: label.to_string(),
            disabled: false,
        }
    }
    
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct SelectProps {
    #[props(optional)]
    pub value: Option<String>,
    #[props(optional)]
    pub placeholder: Option<String>,
    #[props(optional)]
    pub disabled: Option<bool>,
    #[props(optional)]
    pub required: Option<bool>,
    #[props(optional)]
    pub multiple: Option<bool>,
    #[props(optional)]
    pub variant: Option<SelectVariant>,
    #[props(optional)]
    pub size: Option<SelectSize>,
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
    pub options: Option<Vec<SelectOption>>,
    children: Option<Element>,
}

#[component]
pub fn Select(props: SelectProps) -> Element {
    let variant = props.variant.unwrap_or(SelectVariant::Default);
    let size = props.size.unwrap_or(SelectSize::Medium);
    let disabled = props.disabled.unwrap_or(false);
    let required = props.required.unwrap_or(false);
    let multiple = props.multiple.unwrap_or(false);
    
    let mut class_list = vec!["select", variant.class(), size.class()];
    
    if disabled {
        class_list.push("select-disabled");
    }
    
    if let Some(custom_class) = &props.class {
        class_list.push(custom_class);
    }
    
    let class_str = class_list.join(" ");
    
    rsx! {
        div { class: "select-wrapper",
            select {
                class: "{class_str}",
                value: props.value.unwrap_or_default(),
                disabled,
                required,
                multiple,
                id: props.id,
                name: props.name,
                aria_label: props.aria_label,
                aria_describedby: props.aria_describedby,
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
                
                { if let Some(placeholder) = &props.placeholder { rsx!(
                    option { value: "", disabled: true, selected: props.value.is_none() || props.value.as_ref().unwrap().is_empty(), "{placeholder}" }
                ) } else { rsx!(option {}) } }
                
                { if let Some(options) = &props.options {
                    rsx! {
                        { options.iter().map(|opt| rsx!(
                            option {
                                key: "{opt.value}",
                                value: "{opt.value}",
                                disabled: opt.disabled,
                                selected: props.value.as_ref() == Some(&opt.value),
                                "{opt.label}"
                            }
                        )) }
                    }
                } else if let Some(children) = props.children {
                    children
                } else {
                    rsx!(option {})
                } }
            }
            span { class: "select-icon", "⌄" }
        }
    }
}

// Versiones especializadas de Select
#[derive(Props, PartialEq, Clone)]
pub struct LanguageSelectProps {
    #[props(optional)]
    pub value: Option<String>,
    #[props(optional)]
    pub disabled: Option<bool>,
    #[props(optional)]
    pub variant: Option<SelectVariant>,
    #[props(optional)]
    pub size: Option<SelectSize>,
    #[props(optional)]
    pub class: Option<String>,
    #[props(optional)]
    pub id: Option<String>,
    #[props(optional)]
    pub name: Option<String>,
    #[props(optional)]
    pub aria_label: Option<String>,
    #[props(optional)]
    pub oninput: Option<EventHandler<FormEvent>>,
}

#[component]
pub fn LanguageSelect(props: LanguageSelectProps) -> Element {
    let language_options = vec![
        SelectOption::new("es", "Español"),
        SelectOption::new("pt", "Português"),
        SelectOption::new("en", "English"),
        SelectOption::new("fr", "Français"),
        SelectOption::new("de", "Deutsch"),
        SelectOption::new("it", "Italiano"),
    ];
    
    rsx! {
        Select {
            value: props.value,
            disabled: props.disabled,
            variant: props.variant,
            size: props.size,
            class: props.class,
            id: props.id,
            name: props.name,
            aria_label: props.aria_label,
            oninput: props.oninput,
            options: language_options,
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct StatusSelectProps {
    #[props(optional)]
    pub value: Option<String>,
    #[props(optional)]
    pub disabled: Option<bool>,
    #[props(optional)]
    pub variant: Option<SelectVariant>,
    #[props(optional)]
    pub size: Option<SelectSize>,
    #[props(optional)]
    pub class: Option<String>,
    #[props(optional)]
    pub id: Option<String>,
    #[props(optional)]
    pub name: Option<String>,
    #[props(optional)]
    pub aria_label: Option<String>,
    #[props(optional)]
    pub oninput: Option<EventHandler<FormEvent>>,
    #[props(optional)]
    pub status_options: Option<Vec<SelectOption>>,
    #[props(optional)]
    pub include_all_option: Option<bool>,
    #[props(optional)]
    pub all_option_label: Option<String>,
}

#[component]
pub fn StatusSelect(props: StatusSelectProps) -> Element {
    let include_all = props.include_all_option.unwrap_or(true);
    let all_label = props.all_option_label.unwrap_or_else(|| "Todos los estados".to_string());
    
    let mut options = Vec::new();
    
    if include_all {
        options.push(SelectOption::new("", &all_label));
    }
    
    if let Some(status_opts) = &props.status_options {
        options.extend(status_opts.clone());
    } else {
        // Default status options
        options.extend(vec![
            SelectOption::new("Registered", "Registrado"),
            SelectOption::new("InProgress", "En Progreso"),
            SelectOption::new("Harvested", "Cosechado"),
            SelectOption::new("Completed", "Completado"),
            SelectOption::new("Cancelled", "Cancelado"),
        ]);
    }
    
    rsx! {
        Select {
            value: props.value,
            disabled: props.disabled,
            variant: props.variant,
            size: props.size,
            class: props.class,
            id: props.id,
            name: props.name,
            aria_label: props.aria_label,
            oninput: props.oninput,
            options,
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct UnitSelectProps {
    #[props(optional)]
    pub value: Option<String>,
    #[props(optional)]
    pub disabled: Option<bool>,
    #[props(optional)]
    pub variant: Option<SelectVariant>,
    #[props(optional)]
    pub size: Option<SelectSize>,
    #[props(optional)]
    pub class: Option<String>,
    #[props(optional)]
    pub id: Option<String>,
    #[props(optional)]
    pub name: Option<String>,
    #[props(optional)]
    pub aria_label: Option<String>,
    #[props(optional)]
    pub oninput: Option<EventHandler<FormEvent>>,
}

#[component]
pub fn UnitSelect(props: UnitSelectProps) -> Element {
    let unit_options = vec![
        SelectOption::new("kg", "kg"),
        SelectOption::new("tn", "tn"),
        SelectOption::new("qq", "qq"),
        SelectOption::new("lb", "lb"),
        SelectOption::new("g", "g"),
    ];
    
    rsx! {
        Select {
            value: props.value,
            disabled: props.disabled,
            variant: props.variant,
            size: props.size,
            class: props.class,
            id: props.id,
            name: props.name,
            aria_label: props.aria_label,
            oninput: props.oninput,
            options: unit_options,
        }
    }
}
