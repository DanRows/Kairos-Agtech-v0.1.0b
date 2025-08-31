use dioxus::prelude::*;
use crate::components::common::Modal;

/// Tipos de confirmación predefinidos
#[derive(Clone, PartialEq, Debug)]
pub enum ConfirmationType {
    Danger,    // Para acciones destructivas (eliminar, desactivar)
    Warning,   // Para acciones importantes (cambiar roles, etc.)
    Info,      // Para acciones informativas
    Success,   // Para acciones positivas
}

/// Estilos de botones disponibles
#[derive(Clone, PartialEq, Debug)]
pub enum ButtonStyle {
    CancelAccept,  // Cancelar/Aceptar
    NoYes,         // No/Sí
    CloseConfirm,  // Cerrar/Confirmar
    DeleteCancel,  // Eliminar/Cancelar
    Custom,        // Personalizado
}

/// Props para el componente ConfirmationModal
#[derive(Props, Clone, PartialEq)]
pub struct ConfirmationModalProps {
    /// Si el modal está abierto
    pub open: bool,
    /// Título del modal
    pub title: String,
    /// Mensaje principal
    pub message: String,
    /// Tipo de confirmación (afecta colores y estilos)
    #[props(optional)]
    pub confirmation_type: Option<ConfirmationType>,
    /// Estilo de botones
    #[props(optional)]
    pub button_style: Option<ButtonStyle>,
    /// Texto del botón de confirmación
    #[props(optional)]
    pub confirm_text: Option<String>,
    /// Texto del botón de cancelación
    #[props(optional)]
    pub cancel_text: Option<String>,
    /// Si mostrar indicador de carga
    #[props(optional)]
    pub loading: Option<bool>,
    /// Contenido adicional (opcional)
    pub children: Element,
    /// Callback cuando se confirma
    pub on_confirm: EventHandler<()>,
    /// Callback cuando se cancela
    pub on_cancel: EventHandler<()>,
}

/// Componente ConfirmationModal para acciones críticas
#[component]
pub fn ConfirmationModal(props: ConfirmationModalProps) -> Element {
    let confirmation_type = props.confirmation_type.unwrap_or(ConfirmationType::Warning);
    let button_style = props.button_style.unwrap_or(ButtonStyle::CancelAccept);
    let loading = props.loading.unwrap_or(false);

    // Determinar colores y estilos según el tipo
    let (header_bg, header_text, icon, border_color) = match confirmation_type {
        ConfirmationType::Danger => ("bg-red-50", "text-red-800", "⚠️", "border-red-200"),
        ConfirmationType::Warning => ("bg-yellow-50", "text-yellow-800", "⚡", "border-yellow-200"),
        ConfirmationType::Info => ("bg-blue-50", "text-blue-800", "ℹ️", "border-blue-200"),
        ConfirmationType::Success => ("bg-green-50", "text-green-800", "✅", "border-green-200"),
    };

    // Determinar textos de botones según el estilo
    let (cancel_text, confirm_text) = match button_style {
        ButtonStyle::CancelAccept => (
            props.cancel_text.unwrap_or("Cancelar".to_string()),
            props.confirm_text.unwrap_or("Aceptar".to_string())
        ),
        ButtonStyle::NoYes => (
            props.cancel_text.unwrap_or("No".to_string()),
            props.confirm_text.unwrap_or("Sí".to_string())
        ),
        ButtonStyle::CloseConfirm => (
            props.cancel_text.unwrap_or("Cerrar".to_string()),
            props.confirm_text.unwrap_or("Confirmar".to_string())
        ),
        ButtonStyle::DeleteCancel => (
            props.cancel_text.unwrap_or("Cancelar".to_string()),
            props.confirm_text.unwrap_or("Eliminar".to_string())
        ),
        ButtonStyle::Custom => (
            props.cancel_text.unwrap_or("Cancelar".to_string()),
            props.confirm_text.unwrap_or("Confirmar".to_string())
        ),
    };

    // Determinar colores de botones según el tipo
    let (cancel_button_class, confirm_button_class) = match confirmation_type {
        ConfirmationType::Danger => (
            "btn btn-outline btn-secondary",
            "btn btn-danger"
        ),
        ConfirmationType::Warning => (
            "btn btn-outline btn-secondary",
            "btn btn-warning"
        ),
        ConfirmationType::Info => (
            "btn btn-outline btn-secondary",
            "btn btn-primary"
        ),
        ConfirmationType::Success => (
            "btn btn-outline btn-secondary",
            "btn btn-success"
        ),
    };

    rsx! {
        div {
            class: "confirmation-modal-overlay",
            if props.open {
                Modal {
                    open: props.open,
                    title: props.title.clone(),
                                        children: rsx! {
                        // Header personalizado
                        div {
                            class: "flex items-center gap-3 {header_bg} {header_text} px-4 py-3 -m-6 mb-4 rounded-t-lg border-b {border_color}",
                            span { class: "text-2xl", "{icon}" }
                            h3 { class: "text-lg font-semibold", "{props.title}" }
                        }

                        div {
                            class: "space-y-4",
                            // Mensaje principal
                            p {
                                class: "text-gray-700 text-base leading-relaxed",
                                "{props.message}"
                            }

                            // Contenido adicional si existe
                            {props.children}

                            // Información adicional según el tipo
                            match confirmation_type {
                                ConfirmationType::Danger => rsx! {
                                    div {
                                        class: "mt-4 p-3 bg-red-50 border border-red-200 rounded-lg",
                                        p {
                                            class: "text-red-700 text-sm",
                                            "⚠️ Esta acción no se puede deshacer."
                                        }
                                    }
                                },
                                ConfirmationType::Warning => rsx! {
                                    div {
                                        class: "mt-4 p-3 bg-yellow-50 border border-yellow-200 rounded-lg",
                                        p {
                                            class: "text-yellow-700 text-sm",
                                            "⚡ Por favor, revise la acción antes de continuar."
                                        }
                                    }
                                },
                                _ => rsx! { div {} }
                            }
                        }
                    },
                    footer: rsx! {
                        div {
                            class: "flex justify-end gap-3 pt-4 border-t",
                            // Botón de cancelar
                            button {
                                class: "{cancel_button_class}",
                                disabled: loading,
                                onclick: move |_| props.on_cancel.call(()),
                                "{cancel_text}"
                            }

                            // Botón de confirmar
                            button {
                                class: "{confirm_button_class}",
                                disabled: loading,
                                onclick: move |_| props.on_confirm.call(()),
                                if loading {
                                    span { class: "loading-spinner-sm mr-2" }
                                    "Procesando..."
                                } else {
                                    "{confirm_text}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Componentes preconfigurados para casos comunes

/// Modal de confirmación para eliminación
#[component]
pub fn DeleteConfirmationModal(
    open: bool,
    item_name: String,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
    #[props(optional)] loading: Option<bool>
) -> Element {
    rsx! {
        ConfirmationModal {
            open: open,
            title: "Confirmar eliminación".to_string(),
            message: format!("¿Está seguro de que desea eliminar '{}'?\n\nEsta acción no se puede deshacer.", item_name),
            confirmation_type: ConfirmationType::Danger,
            button_style: ButtonStyle::DeleteCancel,
            loading: loading,
            on_confirm: on_confirm,
            on_cancel: on_cancel,
        }
    }
}

/// Modal de confirmación para cambio de rol
#[component]
pub fn RoleChangeConfirmationModal(
    open: bool,
    user_name: String,
    new_role: String,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
    #[props(optional)] loading: Option<bool>
) -> Element {
    rsx! {
        ConfirmationModal {
            open: open,
            title: "Cambiar rol de usuario".to_string(),
            message: format!("¿Cambiar el rol de '{}' a '{}'?\n\nEl usuario perderá sus permisos actuales.", user_name, new_role),
            confirmation_type: ConfirmationType::Warning,
            loading: loading,
            on_confirm: on_confirm,
            on_cancel: on_cancel,
        }
    }
}

/// Modal de confirmación para desactivar
#[component]
pub fn DeactivateConfirmationModal(
    open: bool,
    item_name: String,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
    #[props(optional)] loading: Option<bool>
) -> Element {
    rsx! {
        ConfirmationModal {
            open: open,
            title: "Confirmar desactivación".to_string(),
            message: format!("¿Desactivar '{}'?\n\nEl elemento quedará inactivo pero podrá reactivarse después.", item_name),
            confirmation_type: ConfirmationType::Warning,
            loading: loading,
            on_confirm: on_confirm,
            on_cancel: on_cancel,
        }
    }
}

/// Modal de confirmación genérica para acciones importantes
#[component]
pub fn GenericConfirmationModal(
    open: bool,
    title: String,
    message: String,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
    #[props(optional)] confirmation_type: Option<ConfirmationType>,
    #[props(optional)] loading: Option<bool>
) -> Element {
    rsx! {
        ConfirmationModal {
            open: open,
            title: title,
            message: message,
            confirmation_type: confirmation_type.unwrap_or(ConfirmationType::Info),
            loading: loading,
            on_confirm: on_confirm,
            on_cancel: on_cancel,
        }
    }
}
