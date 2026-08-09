pub(crate) mod single_instance;
pub(crate) mod tray;
pub(crate) mod window_manager;
pub(crate) mod window_state;

pub use window_manager::{show_main_window, show_settings_window};
