use gpui::{
    AnyWindowHandle, App, AppContext as _, BorrowAppContext as _, Global, WindowId, WindowOptions,
};
use gpui_component::{Root, TitleBar};

use super::window_state;

/// Handles for application-level singleton windows.
#[derive(Default)]
struct WindowManager {
    main: Option<AnyWindowHandle>,
    settings: Option<AnyWindowHandle>,
}

impl Global for WindowManager {}

pub fn init(cx: &mut App) {
    cx.set_global(WindowManager::default());

    cx.on_window_closed(|cx, window_id| {
        cx.update_global::<WindowManager, _>(|manager, _cx| {
            manager.remove(window_id);
        });
    })
    .detach();
}

/// Activate the main window, creating it when necessary.
pub fn show_main_window(cx: &mut App) {
    let handle = cx.global::<WindowManager>().main;
    if activate(handle, cx) {
        return;
    }

    cx.update_global::<WindowManager, _>(|manager, _cx| {
        manager.main = None;
    });

    let options = WindowOptions {
        window_bounds: window_state::load(),
        titlebar: Some(TitleBar::title_bar_options()),
        app_owns_titlebar_drag: true,
        ..WindowOptions::default()
    };

    cx.spawn(async move |cx| {
        let result = cx.open_window(options, |window, cx| {
            let page = cx.new(|cx| crate::pages::MainPage::new(window, cx));
            cx.new(|cx| Root::new(page, window, cx))
        });

        match result {
            Ok(handle) => {
                cx.update(|cx| {
                    cx.update_global::<WindowManager, _>(|manager, _cx| {
                        manager.main = Some(handle.into());
                    });
                });
            }
            Err(error) => eprintln!("Failed to open the main window: {error:#}"),
        }
    })
    .detach();
}

/// Activate the settings window, creating it when necessary.
pub fn show_settings_window(cx: &mut App) {
    let handle = cx.global::<WindowManager>().settings;
    if activate(handle, cx) {
        return;
    }

    cx.update_global::<WindowManager, _>(|manager, _cx| {
        manager.settings = None;
    });

    cx.spawn(async move |cx| {
        let options = WindowOptions {
            titlebar: Some(TitleBar::title_bar_options()),
            app_owns_titlebar_drag: true,
            ..WindowOptions::default()
        };

        let result = cx.open_window(options, |window, cx| {
            let page = cx.new(crate::pages::SettingsPage::new);
            cx.new(|cx| Root::new(page, window, cx))
        });

        match result {
            Ok(handle) => {
                cx.update(|cx| {
                    cx.update_global::<WindowManager, _>(|manager, _cx| {
                        manager.settings = Some(handle.into());
                    });
                });
            }
            Err(error) => eprintln!("Failed to open the settings window: {error:#}"),
        }
    })
    .detach();
}

fn activate(handle: Option<AnyWindowHandle>, cx: &mut App) -> bool {
    let Some(handle) = handle else {
        return false;
    };

    handle
        .update(cx, |_, window, _| window.activate_window())
        .is_ok()
}

impl WindowManager {
    fn remove(&mut self, window_id: WindowId) {
        if self
            .main
            .is_some_and(|handle| handle.window_id() == window_id)
        {
            self.main = None;
        }

        if self
            .settings
            .is_some_and(|handle| handle.window_id() == window_id)
        {
            self.settings = None;
        }
    }
}
