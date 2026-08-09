use gpui::{Context, IntoElement, ParentElement as _, Render, Styled as _, Subscription, Window};
use gpui_component::{
    ActiveTheme as _, TitleBar,
    button::{Button, ButtonVariants as _},
    v_flex,
};

pub struct MainPage {
    _window_bounds_subscription: Subscription,
}

impl MainPage {
    /// Create the main application page.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let window_bounds_subscription = cx.observe_window_bounds(window, |_, window, _| {
            if let Err(error) = crate::shell::window_state::save(window.window_bounds()) {
                eprintln!("Failed to save the main window state: {error:#}");
            }
        });

        Self {
            _window_bounds_subscription: window_bounds_subscription,
        }
    }
}

impl Render for MainPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(TitleBar::new().child(env!("CARGO_PKG_NAME")))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(env!("CARGO_PKG_NAME"))
                    .child(
                        v_flex()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(rust_i18n::t!("main.ready").into_owned()),
                    )
                    .child(
                        Button::new("bootstrap-action")
                            .primary()
                            .label(rust_i18n::t!("main.open_settings").into_owned())
                            .on_click(|_, _, cx| {
                                crate::shell::show_settings_window(cx);
                            }),
                    ),
            )
    }
}
