use std::{fs, io::ErrorKind, path::PathBuf};

use anyhow::{Context as _, Result};
use directories::BaseDirs;
use gpui::{App, BorrowAppContext as _, Global};
use gpui_component::{Theme, ThemeMode};
use serde::{Deserialize, Serialize};

const SETTINGS_FILE: &str = "settings.json";

/// User-selectable application theme.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AppTheme {
    #[default]
    Light,
    Dark,
}

/// User-selectable application language.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppLanguage {
    #[default]
    System,
    EnUs,
    ZhCn,
}

impl AppLanguage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::EnUs => "en-US",
            Self::ZhCn => "zh-CN",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "en-US" => Self::EnUs,
            "zh-CN" => Self::ZhCn,
            _ => Self::System,
        }
    }

    fn resolved_locale(self) -> String {
        match self {
            Self::System => match sys_locale::get_locale() {
                Some(locale) if locale.to_ascii_lowercase().starts_with("zh") => "zh-CN".into(),
                _ => "en".into(),
            },
            Self::EnUs => "en".into(),
            Self::ZhCn => "zh-CN".into(),
        }
    }
}

/// General application settings.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct GeneralSettings {
    pub language: AppLanguage,
}

impl AppTheme {
    fn theme_mode(self) -> ThemeMode {
        match self {
            Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
        }
    }
}

/// Appearance-related application settings.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub theme: AppTheme,
}

/// Application-wide user settings.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct AppSettings {
    pub general: GeneralSettings,
    pub appearance: AppearanceSettings,
}

impl Global for AppSettings {}

impl AppSettings {
    pub fn global(cx: &App) -> &Self {
        cx.global::<Self>()
    }
}

/// Load and register application settings.
pub fn init(cx: &mut App) {
    let settings = match load() {
        Ok(settings) => settings,

        Err(error) => {
            eprintln!("Failed to load settings, using defaults: {error:#}");

            AppSettings::default()
        }
    };

    let theme = settings.appearance.theme;
    let language = settings.general.language;

    cx.set_global(settings);
    apply_language(language);
    apply_theme(theme, cx);
}

/// Change and persist the application language.
pub fn set_language(language: AppLanguage, cx: &mut App) {
    if AppSettings::global(cx).general.language == language {
        return;
    }

    cx.update_global::<AppSettings, _>(|settings, _cx| {
        settings.general.language = language;
    });

    apply_language(language);
    crate::shell::tray::refresh_language(cx);
    cx.refresh_windows();

    if let Err(error) = save(AppSettings::global(cx)) {
        eprintln!("Failed to save settings: {error:#}");
    }
}

/// Change the global application theme.
pub fn set_theme(theme: AppTheme, cx: &mut App) {
    if AppSettings::global(cx).appearance.theme == theme {
        return;
    }

    cx.update_global::<AppSettings, _>(|settings, _cx| {
        settings.appearance.theme = theme;
    });

    apply_theme(theme, cx);

    if let Err(error) = save(AppSettings::global(cx)) {
        eprintln!("Failed to save settings: {error:#}");
    }
}

/// Load settings from disk.
///
/// A missing file means the application has not saved settings yet.
fn load() -> Result<AppSettings> {
    let path = settings_path()?;

    let content = match fs::read_to_string(&path) {
        Ok(content) => content,

        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(AppSettings::default());
        }

        Err(error) => {
            return Err(error)
                .with_context(|| format!("failed to read settings file {}", path.display()));
        }
    };

    serde_json::from_str(&content)
        .with_context(|| format!("failed to parse settings file {}", path.display()))
}

/// Save the complete settings object.
fn save(settings: &AppSettings) -> Result<()> {
    let path = settings_path()?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create settings directory {}", parent.display()))?;
    }

    let content = serde_json::to_string_pretty(settings).context("failed to serialize settings")?;

    fs::write(&path, content)
        .with_context(|| format!("failed to write settings file {}", path.display()))
}

/// Return the settings file path.
fn settings_path() -> Result<PathBuf> {
    let base_dirs = BaseDirs::new().context("failed to resolve the configuration directory")?;

    Ok(base_dirs
        .config_dir()
        .join(env!("CARGO_PKG_NAME"))
        .join(SETTINGS_FILE))
}

fn apply_theme(theme: AppTheme, cx: &mut App) {
    Theme::change(theme.theme_mode(), None, cx);
    cx.refresh_windows();
}

fn apply_language(language: AppLanguage) {
    rust_i18n::set_locale(&language.resolved_locale());
}
