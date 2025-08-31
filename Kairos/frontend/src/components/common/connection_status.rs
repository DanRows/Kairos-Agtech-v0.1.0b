use dioxus::prelude::*;

/// Estados posibles de conexión
#[derive(Clone, PartialEq, Debug)]
pub enum ConnectionState {
    Online,
    Offline,
}

/// Hook personalizado para gestionar el estado de conexión
pub fn use_connection_status() -> (ConnectionState, Callback<()>) {
    let mut connection_state = use_signal(|| {
        if let Some(window) = web_sys::window() {
            let navigator = window.navigator();
            if navigator.on_line() {
                ConnectionState::Online
            } else {
                ConnectionState::Offline
            }
        } else {
            ConnectionState::Online
        }
    });

    let check_connection = Callback::new(move |_| {
        if let Some(window) = web_sys::window() {
            let navigator = window.navigator();
            let online = navigator.on_line();
            if online {
                connection_state.set(ConnectionState::Online);
            } else {
                connection_state.set(ConnectionState::Offline);
            }
        }
    });

    (connection_state(), check_connection)
}