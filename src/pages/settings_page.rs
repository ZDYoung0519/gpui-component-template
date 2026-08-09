use gpui::{
    App, Context, FocusHandle, Focusable, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window,
};
use gpui_component::{
    ActiveTheme as _, Icon, IconName, TitleBar,
    setting::{SettingField, SettingGroup, SettingItem, SettingPage, Settings},
    v_flex,
};

use crate::services::settings::{AppLanguage, AppSettings, AppTheme, set_language, set_theme};

/// The application settings page.
pub struct SettingsPage {
    focus_handle: FocusHandle,
}

impl SettingsPage {
    /// Create the application settings page.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
        }
    }

    fn pages(&self) -> Vec<SettingPage> {
        vec![
            SettingPage::new(rust_i18n::t!("settings.appearance").into_owned())
                .default_open(true)
                .icon(Icon::new(IconName::Palette))
                .group(
                    SettingGroup::new()
                        .title(rust_i18n::t!("settings.theme").into_owned())
                        .item(
                            SettingItem::new(
                                rust_i18n::t!("settings.dark_mode").into_owned(),
                                SettingField::switch(
                                    |cx: &App| {
                                        AppSettings::global(cx).appearance.theme == AppTheme::Dark
                                    },
                                    |is_dark: bool, cx: &mut App| {
                                        let theme = if is_dark {
                                            AppTheme::Dark
                                        } else {
                                            AppTheme::Light
                                        };

                                        set_theme(theme, cx);
                                    },
                                )
                                .default_value(false),
                            )
                            .description(
                                rust_i18n::t!("settings.dark_mode_description").into_owned(),
                            ),
                        ),
                )
                .group(
                    SettingGroup::new()
                        .title(rust_i18n::t!("settings.language").into_owned())
                        .item(
                            SettingItem::new(
                                rust_i18n::t!("settings.display_language").into_owned(),
                                SettingField::dropdown(
                                    vec![
                                        (
                                            AppLanguage::System.as_str().into(),
                                            rust_i18n::t!("languages.system").into_owned().into(),
                                        ),
                                        (
                                            AppLanguage::ZhCn.as_str().into(),
                                            rust_i18n::t!("languages.zh_cn").into_owned().into(),
                                        ),
                                        (
                                            AppLanguage::EnUs.as_str().into(),
                                            rust_i18n::t!("languages.en_us").into_owned().into(),
                                        ),
                                    ],
                                    |cx: &App| {
                                        SharedString::from(
                                            AppSettings::global(cx).general.language.as_str(),
                                        )
                                    },
                                    |value: SharedString, cx: &mut App| {
                                        set_language(AppLanguage::from_str(value.as_str()), cx);
                                    },
                                )
                                .default_value(AppLanguage::System.as_str()),
                            )
                            .description(
                                rust_i18n::t!("settings.language_description").into_owned(),
                            ),
                        ),
                ),
        ]
    }
}

impl Focusable for SettingsPage {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(TitleBar::new().child(rust_i18n::t!("settings.title").into_owned()))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .child(Settings::new("application-settings").pages(self.pages())),
            )
    }
}
