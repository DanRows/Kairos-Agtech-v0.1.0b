use dioxus::prelude::*;
use crate::hooks::use_flash_message;

#[component]
pub fn DashboardProducerPage() -> Element {
    let flash_banner = use_flash_message();
    rsx! {
        {flash_banner}
        crate::pages::dashboard_producer::DashboardProducer {}
    }
}

#[component]
pub fn DashboardConsumerPage() -> Element {
    let flash_banner = use_flash_message();
    rsx! {
        {flash_banner}
        crate::pages::dashboard_consumer::DashboardConsumer {}
    }
}

#[component]
pub fn DashboardTransporterPage() -> Element {
    let flash_banner = use_flash_message();
    rsx! {
        {flash_banner}
        crate::pages::dashboard_transporter::DashboardTransporter {}
    }
}

#[component]
pub fn DashboardAdminPage() -> Element {
    let flash_banner = use_flash_message();
    rsx! {
        {flash_banner}
        crate::pages::dashboard_admin::DashboardAdmin {}
    }
}
