use std::time::Duration;

use anyhow::{Context as _, Result};
use gpui::{App, Global};
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{Menu, MenuEvent, MenuItem},
};

const APP_ICON: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/icons/app-icon.ico"
));

struct TrayState {
    // TrayIcon removes itself when dropped, so it must be owned for the whole
    // application lifetime.
    _icon: TrayIcon,
    show: MenuItem,
    quit: MenuItem,
}

impl Global for TrayState {}

pub fn init(cx: &mut App) -> Result<()> {
    let menu = Menu::new();
    let show = MenuItem::new(rust_i18n::t!("tray.open"), true, None);
    let quit = MenuItem::new(rust_i18n::t!("tray.quit"), true, None);
    menu.append_items(&[&show, &quit])
        .context("could not build the tray menu")?;

    let icon = TrayIconBuilder::new()
        .with_tooltip("NoiA")
        .with_icon(app_icon()?)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(true)
        .build()
        .context("could not register the tray icon")?;

    let show_id = show.id().clone();
    let quit_id = quit.id().clone();
    cx.set_global(TrayState {
        _icon: icon,
        show,
        quit,
    });

    // tray-icon exposes global channels. Polling them from a GPUI task keeps
    // all App and Window operations on GPUI's foreground thread.
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;

            let mut should_show = false;
            let mut should_quit = false;
            for event in MenuEvent::receiver().try_iter() {
                should_show |= event.id == show_id;
                should_quit |= event.id == quit_id;
            }
            if should_show {
                cx.update(crate::shell::show_main_window);
            }
            if should_quit {
                cx.update(|cx| cx.quit());
                break;
            }
        }
    })
    .detach();

    Ok(())
}

/// Update native menu labels after the application locale changes.
pub fn refresh_language(cx: &mut App) {
    if let Some(tray) = cx.try_global::<TrayState>() {
        tray.show.set_text(rust_i18n::t!("tray.open"));
        tray.quit.set_text(rust_i18n::t!("tray.quit"));
    }
}

fn app_icon() -> Result<Icon> {
    let image = image::load_from_memory_with_format(APP_ICON, image::ImageFormat::Ico)
        .context("could not decode assets/icons/app-icon.ico")?
        .into_rgba8();
    let (width, height) = image.dimensions();

    Icon::from_rgba(image.into_raw(), width, height)
        .context("could not create the tray icon from assets/icons/app-icon.ico")
}
