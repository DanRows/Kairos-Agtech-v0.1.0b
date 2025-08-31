use dioxus::prelude::*;
// Imports removidos - no se usan en este archivo
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
pub struct PaginationState {
    pub page: usize,
    pub per_page: usize,
    pub total: usize,
}

#[derive(Props, PartialEq, Clone)]
pub struct PaginationProps {
    pub state: PaginationState,
    pub on_change: EventHandler<PaginationState>,
}

#[component]
pub fn Pagination(props: PaginationProps) -> Element {
    let total_pages = props.state.total.div_ceil(props.state.per_page).max(1);
    let page = props.state.page.min(total_pages - 1);
    let to_page = move |p: usize| {
        let new_state = PaginationState { page: p.min(total_pages - 1), ..props.state };
        props.on_change.call(new_state);
    };
    rsx! {
        div { class: "pagination",
            button { class: "page-btn", disabled: page == 0, onclick: move |_| to_page(0), "⟨⟨" }
            button { class: "page-btn", disabled: page == 0, onclick: move |_| to_page(page.saturating_sub(1)), "⟨" }
            { (0..total_pages.min(5)).map(|i| rsx!(
                button { key: "p-{i}", class: "page-btn", aria_current: if i==page { "page" } else { "false" }, onclick: move |_| to_page(i), "{i+1}" }
            )) }
            button { class: "page-btn", disabled: page + 1 >= total_pages, onclick: move |_| to_page(page + 1), "⟩" }
            button { class: "page-btn", disabled: page + 1 >= total_pages, onclick: move |_| to_page(total_pages - 1), "⟩⟩" }
        }
    }
}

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
pub struct DataTableProps {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>, // cada fila: celdas como String
    #[props(optional)]
    pub empty_title: Option<String>,
    #[props(optional)]
    pub empty_subtitle: Option<String>,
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
pub fn DataTable(props: DataTableProps) -> Element {
    if props.rows.is_empty() {
        let title = props.empty_title.clone().unwrap_or("Sin datos".to_string());
        let subtitle = props
            .empty_subtitle
            .clone()
            .unwrap_or("No se encontraron registros".to_string());
        return rsx! {
            div { class: "empty",
                div { class: "empty-title", "{title}" }
                div { class: "empty-subtitle", "{subtitle}" }
            }
        };
    }
    rsx! {
        div { class: "table-container",
            table { class: "table",
                thead { tr { { props.headers.iter().map(|h| rsx!( th { "{h}" } )) } } }
                tbody {
                    { props.rows.iter().map(|cells| rsx!(
                        tr { { cells.iter().map(|c| rsx!( td { "{c}" } )) } }
                    )) }
                }
            }
        }
    }
}


