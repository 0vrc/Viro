//! The main window: its material, its theme, and the moment it shows.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::window::{Color, Effect, EffectsBuilder};
use tauri::{App, AppHandle, Manager, State, Theme, WebviewWindow, WebviewWindowBuilder};
use viro_windows::version::windows_build;

/// Windows 11 draws glass behind a window. On Windows 10 it lags behind a
/// window that moves, so VIRO stays solid there.
const FIRST_BUILD_WITH_MICA: u32 = 22000;
const FIRST_BUILD_WITH_MICA_ALT: u32 = 22523;

const CLEAR: Color = Color(0, 0, 0, 0);
/// The colours Windows uses for a window without glass.
const SOLID_LIGHT: Color = Color(0xf3, 0xf3, 0xf3, 0xff);
const SOLID_DARK: Color = Color(0x20, 0x20, 0x20, 0xff);

/// The part of the look that the page cannot draw.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
pub struct WindowLook {
    theme: WindowTheme,
    glass: Glass,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
#[serde(rename_all = "camelCase")]
pub enum WindowTheme {
    #[default]
    System,
    Light,
    Dark,
}

/// How much of the wallpaper shows through the window.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Glass {
    Solid,
    Subtle,
    #[default]
    Full,
}

impl Glass {
    fn effect(self, build: u32) -> Option<Effect> {
        match self {
            Self::Full if build >= FIRST_BUILD_WITH_MICA_ALT => Some(Effect::Tabbed),
            Self::Full | Self::Subtle if build >= FIRST_BUILD_WITH_MICA => Some(Effect::Mica),
            _ => None,
        }
    }
}

pub fn open(app: &App) -> tauri::Result<()> {
    let glass = windows_build() >= FIRST_BUILD_WITH_MICA;
    let look = saved(app.handle());
    app.manage(Mutex::new(look));
    let window = WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
        // A see-through page without glass would show what is behind the window.
        .initialization_script(format!("window.__VIRO_GLASS__ = {glass};"))
        .transparent(glass)
        .no_redirection_bitmap(glass)
        .build()?;
    dress(&window, look)?;
    window.show()
}

/// The page owns the look. The window keeps a copy of its part, so the next
/// start has the right colours before the page has loaded.
#[tauri::command]
pub fn set_window_look(
    window: WebviewWindow,
    current: State<'_, Mutex<WindowLook>>,
    look: WindowLook,
) {
    let mut current = current.lock().unwrap_or_else(|broken| broken.into_inner());
    if *current == look {
        return;
    }
    *current = look;
    // Cosmetic only. A refusal leaves the window as it was.
    let _ = dress(&window, look);
    if let (Some(file), Ok(text)) = (file(window.app_handle()), serde_json::to_vec(&look)) {
        let _ = fs::write(file, text);
    }
}

fn dress(window: &WebviewWindow, look: WindowLook) -> tauri::Result<()> {
    window.set_theme(match look.theme {
        WindowTheme::System => None,
        WindowTheme::Light => Some(Theme::Light),
        WindowTheme::Dark => Some(Theme::Dark),
    })?;
    let effect = look.glass.effect(windows_build());
    // Without this the web view is white until the page has loaded.
    window.set_background_color(Some(match (effect, window.theme()?) {
        (Some(_), _) => CLEAR,
        (None, Theme::Light) => SOLID_LIGHT,
        (None, _) => SOLID_DARK,
    }))?;
    window.set_effects(effect.map(|effect| EffectsBuilder::new().effect(effect).build()))
}

fn saved(app: &AppHandle) -> WindowLook {
    file(app)
        .and_then(|file| fs::read(file).ok())
        .and_then(|text| serde_json::from_slice(&text).ok())
        .unwrap_or_default()
}

fn file(app: &AppHandle) -> Option<PathBuf> {
    let folder = app.path().app_local_data_dir().ok()?;
    Some(folder.join("window.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_gets_only_the_material_its_windows_can_draw() {
        assert_eq!(Glass::Full.effect(26100), Some(Effect::Tabbed));
        assert_eq!(Glass::Full.effect(22000), Some(Effect::Mica));
        assert_eq!(Glass::Subtle.effect(26100), Some(Effect::Mica));
        assert_eq!(Glass::Solid.effect(26100), None);
        assert_eq!(Glass::Full.effect(19045), None);
    }
}
