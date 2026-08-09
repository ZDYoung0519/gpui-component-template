pub mod settings;

use gpui::App;

/// Initialize application-wide services.
pub fn init(cx: &mut App) {
    settings::init(cx);
}
