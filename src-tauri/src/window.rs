//! The main window: its material, its theme, and the moment it shows.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::{Deserialize, Serialize};
use tauri::window::{Color, Effect, EffectsBuilder};
use tauri::{AppHandle, Manager, State, Theme, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use viro_windows::{title_bar, version::windows_build};

use crate::background::Background;

/// Windows 11 draws glass behind a window. On Windows 10 it lags behind a
/// window that moves, so VIRO stays solid there.
const FIRST_BUILD_WITH_MICA: u32 = 22000;
const FIRST_BUILD_WITH_MICA_ALT: u32 = 22523;

/// The colours Windows uses for a window without glass.
const SOLID_LIGHT: [u8; 3] = [0xf3; 3];
const SOLID_DARK: [u8; 3] = [0x20; 3];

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

/// Brings the window back, or makes a new one after it was closed to the tray.
pub fn show(app: &AppHandle) {
    let app = app.clone();
    // Windows cannot make a web view while it is still handling a click.
    std::thread::spawn(move || {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        } else {
            let _ = open(&app);
        }
    });
}

/// A double click on the icon, or on VIRO itself, asks for a window twice. The
/// second one does nothing while the first is still being made.
pub fn open(app: &AppHandle) -> tauri::Result<()> {
    static OPENING: AtomicBool = AtomicBool::new(false);
    if OPENING.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let opened = build(app);
    OPENING.store(false, Ordering::Release);
    opened
}

fn build(app: &AppHandle) -> tauri::Result<()> {
    let glass = windows_build() >= FIRST_BUILD_WITH_MICA;
    let look = saved(app);
    app.manage(Mutex::new(look));
    let window = WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
        // A see-through page without glass would show what is behind the window.
        .initialization_script(format!("window.__VIRO_GLASS__ = {glass};"))
        .transparent(glass)
        .no_redirection_bitmap(glass)
        .build()?;
    dress(&window, look)?;
    window.on_window_event({
        let window = window.clone();
        let background = Arc::clone(&app.state::<Arc<Background>>());
        move |event| match event {
            // The page follows Windows by itself, but what is behind it does not.
            WindowEvent::ThemeChanged(theme) => {
                let look = *lock(&window.state());
                let _ = paint(&window, look, *theme);
            }
            // Closing to the tray frees the memory of the page, unless
            // something would be lost with it.
            WindowEvent::CloseRequested { api, .. }
                if background.settings().close_to_tray && background.needs_page() =>
            {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Resized(_)
                if background.settings().minimise_to_tray
                    && window.is_minimized().unwrap_or(false) =>
            {
                let _ = window.hide();
            }
            _ => {}
        }
    });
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
    // A new theme asks for the look again, so the lock has to be free by then.
    if std::mem::replace(&mut *lock(&current), look) == look {
        return;
    }
    // Cosmetic only. A refusal leaves the window as it was.
    let _ = dress(&window, look);
    if let (Some(file), Ok(text)) = (file(window.app_handle()), serde_json::to_vec(&look)) {
        let _ = fs::write(file, text);
    }
}

fn lock(look: &Mutex<WindowLook>) -> MutexGuard<'_, WindowLook> {
    look.lock().unwrap_or_else(|broken| broken.into_inner())
}

fn dress(window: &WebviewWindow, look: WindowLook) -> tauri::Result<()> {
    window.set_theme(match look.theme {
        WindowTheme::System => None,
        WindowTheme::Light => Some(Theme::Light),
        WindowTheme::Dark => Some(Theme::Dark),
    })?;
    paint(window, look, window.theme()?)
}

/// Everything behind the page.
fn paint(window: &WebviewWindow, look: WindowLook, theme: Theme) -> tauri::Result<()> {
    let effect = look.glass.effect(windows_build());
    let solid = match (effect, theme) {
        (Some(_), _) => None,
        (None, Theme::Light) => Some(SOLID_LIGHT),
        (None, _) => Some(SOLID_DARK),
    };
    // Without this the web view is white until the page has loaded.
    window.set_background_color(Some(match solid {
        Some([red, green, blue]) => Color(red, green, blue, 0xff),
        None => Color(0, 0, 0, 0),
    }))?;
    // Cosmetic only. A refusal leaves the title bar in the colour of Windows.
    let _ = title_bar::paint(window.hwnd()?, solid);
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
