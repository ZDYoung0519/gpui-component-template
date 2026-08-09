#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod pages;
mod services;
mod shell;

rust_i18n::i18n!("locales", fallback = "en");

use gpui::App;
use gpui_component_assets::Assets;

fn main() {
    install_panic_handler();

    // The guard must live until `Application::run` returns. Dropping it would
    // release the operating-system lock and allow another process to start.
    let _instance_guard = match shell::single_instance::acquire() {
        Ok(Some(guard)) => guard,
        Ok(None) => return,
        Err(error) => {
            eprintln!("Failed to acquire the single-instance lock: {error:#}");
            return;
        }
    };

    gpui_platform::application().with_assets(Assets).run(run);
}

/// Initialize and run the application.
fn run(cx: &mut App) {
    // GPUI Component must be initialized before any of its APIs are used.
    gpui_component::init(cx);

    services::init(cx);
    shell::window_manager::init(cx);
    if let Err(error) = shell::tray::init(cx) {
        eprintln!("Failed to initialize the system tray: {error:#}");
    }
    shell::show_main_window(cx);
}

fn install_panic_handler() {
    std::panic::set_hook(Box::new(|panic_info| {
        eprintln!("Application encountered a fatal error: {panic_info}");
    }));
}
