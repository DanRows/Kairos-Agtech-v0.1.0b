use dioxus::prelude::*;
use crate::components::common::EmptyState;
use std::collections::HashMap;

#[derive(Clone, PartialEq)]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Clone, PartialEq)]
pub struct SortState {
    pub column: String,
    pub direction: SortDirection,
}

#[derive(Clone, PartialEq)]
pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub sortable: bool,
    pub width: Option<String>,
    pub align: Option<String>, // "left", "center", "right"
}

impl TableColumn {
    pub fn new(key: &str, label: &str) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            sortable: false,
            width: None,
            align: None,
        }
    }
    
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }
    
    pub fn width(mut self, width: &str) -> Self {
        self.width = Some(width.to_string());
        self
    }
    
    pub fn align(mut self, align: &str) -> Self {
        self.align = Some(align.to_string());
        self
    }
}

#[derive(Clone, PartialEq)]
pub struct TableRow {
    pub id: String,
    pub cells: HashMap<String, String>,
    pub actions: Option<Element>,
    pub selectable: bool,
    pub selected: bool,
}

impl TableRow {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            cells: HashMap::new(),
            actions: None,
            selectable: false,
            selected: false,
        }
    }
    
    pub fn cell(mut self, key: &str, value: &str) -> Self {
        self.cells.insert(key.to_string(), value.to_string());
        self
    }
    
    pub fn selectable(mut self) -> Self {
        self.selectable = true;
        self
    }
    
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct EnhancedTableProps {
    pub columns: Vec<TableColumn>,
    pub rows: Vec<TableRow>,
    #[props(optional)]
    pub loading: Option<bool>,
    #[props(optional)]
    pub sort_state: Option<SortState>,
    #[props(optional)]
    pub on_sort: Option<EventHandler<SortState>>,
    #[props(optional)]
    pub on_row_select: Option<EventHandler<String>>, // row id
    #[props(optional)]
    pub on_select_all: Option<EventHandler<bool>>,
    #[props(optional)]
    pub selectable: Option<bool>,
    #[props(optional)]
    pub empty_title: Option<String>,
    #[props(optional)]
    pub empty_subtitle: Option<String>,
    #[props(optional)]
    pub empty_icon: Option<String>,
    #[props(optional)]
    pub empty_cta: Option<Element>,
    #[props(optional)]
    pub class: Option<String>,
    #[props(optional)]
    pub responsive: Option<bool>,
}

#[component]
pub fn EnhancedTable(props: EnhancedTableProps) -> Element {
    let loading = props.loading.unwrap_or(false);
    let selectable = props.selectable.unwrap_or(false);
    let responsive = props.responsive.unwrap_or(true);
    
    let mut table_class = vec!["table", "table-enhanced"];
    if responsive {
        table_class.push("table-responsive");
    }
    if let Some(custom_class) = &props.class {
        table_class.push(custom_class);
    }
    let table_class_str = table_class.join(" ");
    
    // Calcular estado de selección
    let selected_count = props.rows.iter().filter(|r| r.selected).count();
    let all_selected = !props.rows.is_empty() && selected_count == props.rows.len();
    let _some_selected = selected_count > 0 && selected_count < props.rows.len();
    
    if loading {
        return rsx! {
            div { class: "table-loading",
                div { class: "skeleton-table",
                    { (0..5).map(|_| rsx!(
                        div { class: "skeleton-row",
                            { (0..props.columns.len()).map(|_| rsx!(
                                div { class: "skeleton-cell" }
                            )) }
                        }
                    )) }
                }
            }
        };
    }
    
    if props.rows.is_empty() {
        let title = props.empty_title.clone().unwrap_or("Sin datos".to_string());
        let subtitle = props.empty_subtitle.clone().unwrap_or("No se encontraron registros".to_string());
        let icon = props.empty_icon.clone().unwrap_or("📄".to_string());
        
        return rsx! {
            EmptyState {
                icon: Some(icon),
                title,
                subtitle: Some(subtitle),
                cta: props.empty_cta
            }
        };
    }
    
    rsx! {
        div { class: "table-container",
            table { class: "{table_class_str}",
                thead {
                    tr { class: "table-header-row",
                        { if selectable { rsx!(
                            th { class: "table-select-header",
                                input {
                                    r#type: "checkbox",
                                    checked: all_selected,
                                    // indeterminate not supported in dioxus, but checked handles the logic
                                    onchange: move |_| {
                                        if let Some(handler) = &props.on_select_all {
                                            handler.call(!all_selected);
                                        }
                                    },
                                    aria_label: "Seleccionar todo"
                                }
                            }
                        ) } else { rsx!(th {}) } }
                        
                        { props.columns.iter().enumerate().map(|(idx, col)| {
                            let is_sorted = props.sort_state.as_ref().is_some_and(|s| s.column == col.key);
                            let sort_direction = if is_sorted {
                                props.sort_state.as_ref().map(|s| &s.direction)
                            } else {
                                None
                            };
                            
                            let mut th_class = vec!["table-header"];
                            if col.sortable {
                                th_class.push("table-sortable");
                            }
                            if is_sorted {
                                th_class.push("table-sorted");
                            }
                            
                            let th_class_str = th_class.join(" ");
                            let col_key = col.key.clone();
                            let col_label = col.label.clone();
                            let col_sortable = col.sortable;
                            let col_width = col.width.clone();
                            let current_direction = sort_direction.cloned();
                            
                            rsx!(
                                th {
                                    key: "{idx}",
                                    class: "{th_class_str}",
                                    style: col_width.as_ref().map(|w| format!("width: {}", w)),
                                    onclick: move |_| {
                                        if col_sortable {
                                            if let Some(handler) = &props.on_sort {
                                                let new_direction = if is_sorted {
                                                    match current_direction {
                                                        Some(SortDirection::Asc) => SortDirection::Desc,
                                                        Some(SortDirection::Desc) => SortDirection::Asc,
                                                        None => SortDirection::Asc,
                                                    }
                                                } else {
                                                    SortDirection::Asc
                                                };
                                                handler.call(SortState {
                                                    column: col_key.clone(),
                                                    direction: new_direction,
                                                });
                                            }
                                        }
                                    },
                                    
                                    span { class: "table-header-text", "{col_label}" }
                                    
                                    { if col_sortable { rsx!(
                                        span { class: "table-sort-indicator",
                                            { match sort_direction {
                                                Some(SortDirection::Asc) => "↑",
                                                Some(SortDirection::Desc) => "↓",
                                                None => "↕",
                                            } }
                                        }
                                    ) } else { rsx!(span {}) } }
                                }
                            )
                        }) }
                        
                        // Columna de acciones si alguna fila tiene acciones
                        { if props.rows.iter().any(|r| r.actions.is_some()) { rsx!(
                            th { class: "table-actions-header", "Acciones" }
                        ) } else { rsx!(th {}) } }
                    }
                }
                tbody {
                    { props.rows.iter().map(|row| {
                        let row_id = row.id.clone();
                        let is_selected = row.selected;
                        
                        let mut row_class = vec!["table-row"];
                        if is_selected {
                            row_class.push("table-row-selected");
                        }
                        if row.selectable {
                            row_class.push("table-row-selectable");
                        }
                        
                        let row_class_str = row_class.join(" ");
                        
                        rsx!(
                            tr {
                                key: "{row.id}",
                                class: "{row_class_str}",
                                
                                { if selectable { rsx!(
                                    td { class: "table-select-cell",
                                        { if row.selectable { rsx!(
                                            input {
                                                r#type: "checkbox",
                                                checked: is_selected,
                                                onchange: move |_| {
                                                    if let Some(handler) = &props.on_row_select {
                                                        handler.call(row_id.clone());
                                                    }
                                                },
                                                aria_label: "Seleccionar fila"
                                            }
                                        ) } else { rsx!(span {}) } }
                                    }
                                ) } else { rsx!(td {}) } }
                                
                                { props.columns.iter().enumerate().map(|(col_idx, col)| {
                                    let cell_value = row.cells.get(&col.key).cloned().unwrap_or_default();
                                    let cell_class_str = if let Some(align) = &col.align {
                                        format!("table-cell table-cell-{}", align)
                                    } else {
                                        "table-cell".to_string()
                                    };
                                    
                                    rsx!(
                                        td {
                                            key: "{col_idx}",
                                            class: "{cell_class_str}",
                                            "{cell_value}"
                                        }
                                    )
                                }) }
                                
                                { if row.actions.is_some() { rsx!(
                                    td { class: "table-actions-cell",
                                        div { class: "table-actions",
                                            {row.actions.clone()}
                                        }
                                    }
                                ) } else { rsx!(td {}) } }
                            }
                        )
                    }) }
                }
            }
        }
    }
}
