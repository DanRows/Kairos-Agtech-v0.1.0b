use dioxus::prelude::*;
use crate::hooks::use_i18n;
use kairos_common::Language;

fn get_language_name(lang: &Language) -> &'static str {
    match lang {
        Language::Spanish => "Español",
        Language::English => "English",
        Language::Portuguese => "Português",
        Language::French => "Français",
        Language::German => "Deutsch",
        Language::Italian => "Italiano",
        Language::Russian => "Русский",
        Language::Chinese => "中文",
        Language::Japanese => "日本語",
        Language::Korean => "한국어",
    }
}

#[component]
pub fn LanguageSelector() -> Element {
    let mut language = use_i18n();
    let mut is_open = use_signal(|| false);
    
        let current_lang = language();
    let current_name = get_language_name(&current_lang);

    rsx! {
        div {
            class: "language-selector-wrapper",

            button {
                class: "language-selector-button",
                onclick: move |_| {
                    let current = *is_open.read();
                    is_open.set(!current);
                },
                "aria-label": "Seleccionar idioma",
                r#type: "button",

                div {
                    class: "language-selector-content",
                    span {
                        class: "language-text",
                        "{current_name}"
                    }
                    svg {
                        class: format!("language-chevron {}", if *is_open.read() { "rotated" } else { "" }),
                        width: "16",
                        height: "16",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        view_box: "0 0 24 24",
                        path { d: "M6 9l6 6 6-6" }
                    }
                }
            }

            {
                if *is_open.read() {
                    Some(rsx! {
                        div {
                            class: "language-dropdown",

                            button {
                                class: format!("language-option {}", if current_lang == Language::Spanish { "active" } else { "" }),
                                onclick: move |_| {
                                    language.set(Language::Spanish);
                                    is_open.set(false);
                                },
                                r#type: "button",
                                "Español"
                            }

                            button {
                                class: format!("language-option {}", if current_lang == Language::English { "active" } else { "" }),
                                onclick: move |_| {
                                    language.set(Language::English);
                                    is_open.set(false);
                                },
                                r#type: "button",
                                "English"
                            }

                            button {
                                class: format!("language-option {}", if current_lang == Language::Portuguese { "active" } else { "" }),
                                onclick: move |_| {
                                    language.set(Language::Portuguese);
                                    is_open.set(false);
                                },
                                r#type: "button",
                                "Português"
                            }

                            button {
                                class: format!("language-option {}", if current_lang == Language::French { "active" } else { "" }),
                                onclick: move |_| {
                                    language.set(Language::French);
                                    is_open.set(false);
                                },
                                r#type: "button",
                                "Français"
                            }

                            button {
                                class: format!("language-option {}", if current_lang == Language::German { "active" } else { "" }),
                                onclick: move |_| {
                                    language.set(Language::German);
                                    is_open.set(false);
                                },
                                r#type: "button",
                                "Deutsch"
                            }
                        }
                    })
                } else {
                    None
                }
            }
        }
        
        {
            if *is_open.read() {
                Some(rsx! {
                    div {
                        class: "language-overlay",
                        onclick: move |_| is_open.set(false),
                    }
                })
            } else {
                None
            }
        }
    }
}
