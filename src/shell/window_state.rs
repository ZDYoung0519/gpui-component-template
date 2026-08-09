use std::path::PathBuf;

use anyhow::{Context as _, Result};
use directories::BaseDirs;
use gpui::{Bounds, WindowBounds, point, px, size};
use serde::{Deserialize, Serialize};

const WINDOW_STATE_FILE: &str = "window-state.json";

/// Serializable window geometry.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct StoredBounds {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

/// Serializable GPUI window state.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
enum StoredWindowBounds {
    Windowed(StoredBounds),
    Maximized(StoredBounds),
    Fullscreen(StoredBounds),
}

impl From<WindowBounds> for StoredWindowBounds {
    fn from(bounds: WindowBounds) -> Self {
        match bounds {
            WindowBounds::Windowed(bounds) => Self::Windowed(StoredBounds::from(bounds)),
            WindowBounds::Maximized(bounds) => Self::Maximized(StoredBounds::from(bounds)),
            WindowBounds::Fullscreen(bounds) => Self::Fullscreen(StoredBounds::from(bounds)),
        }
    }
}

impl From<Bounds<gpui::Pixels>> for StoredBounds {
    fn from(bounds: Bounds<gpui::Pixels>) -> Self {
        Self {
            x: bounds.origin.x.as_f32(),
            y: bounds.origin.y.as_f32(),
            width: bounds.size.width.as_f32(),
            height: bounds.size.height.as_f32(),
        }
    }
}

impl From<StoredWindowBounds> for WindowBounds {
    fn from(bounds: StoredWindowBounds) -> Self {
        match bounds {
            StoredWindowBounds::Windowed(bounds) => WindowBounds::Windowed(bounds.into()),
            StoredWindowBounds::Maximized(bounds) => WindowBounds::Maximized(bounds.into()),
            StoredWindowBounds::Fullscreen(bounds) => WindowBounds::Fullscreen(bounds.into()),
        }
    }
}

impl From<StoredBounds> for Bounds<gpui::Pixels> {
    fn from(bounds: StoredBounds) -> Self {
        Bounds {
            origin: point(px(bounds.x), px(bounds.y)),
            size: size(px(bounds.width), px(bounds.height)),
        }
    }
}

/// Read the last persisted main-window bounds.
///
/// Invalid or missing state is treated as no saved state.
pub fn load() -> Option<WindowBounds> {
    try_load().ok()
}

fn try_load() -> Result<WindowBounds> {
    let path = state_path()?;
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("failed to read {}", path.display()))?;

    let stored = serde_json::from_str::<StoredWindowBounds>(&content)
        .with_context(|| format!("failed to parse {}", path.display()))?;

    Ok(stored.into())
}

/// Persist the current main-window bounds.
pub fn save(bounds: WindowBounds) -> Result<()> {
    let path = state_path()?;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }

    let content = serde_json::to_string_pretty(&StoredWindowBounds::from(bounds))?;

    std::fs::write(&path, content)
        .with_context(|| format!("failed to write {}", path.display()))?;

    Ok(())
}

fn state_path() -> Result<PathBuf> {
    let base_dirs =
        BaseDirs::new().context("failed to resolve the application configuration directory")?;

    Ok(base_dirs
        .config_dir()
        .join(env!("CARGO_PKG_NAME"))
        .join(WINDOW_STATE_FILE))
}
