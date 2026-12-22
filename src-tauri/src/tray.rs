//! VIRO's icon next to the clock. It is there for as long as VIRO runs, so a
//! hidden window can always be opened again.

use std::sync::Arc;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle};
use viro_core::memory::Trigger;
use viro_windows::toast;

use crate::background::Background;
use crate::window;

const ID: &str = "viro";

pub fn create(app: &App, background: Arc<Background>) -> tauri::Result<()> {
    let item = |id: &str, name: &str| MenuItem::with_id(app, id, name, true, None::<&str>);
    let menu = Menu::with_items(
        app,
        &[
            &item("open", "Open VIRO")?,
            &item("clean", "Clean memory")?,
            &PredefinedMenuItem::separator(app)?,
            &item("exit", "Exit")?,
        ],
    )?;
    let mut tray = TrayIconBuilder::with_id(ID)
        .tooltip("VIRO")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "open" => window::show(app),
            "clean" => background.clean_soon(Trigger::Tray),
            "exit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                window::show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Shows a notification from the icon. It is extra, so a refusal is ignored.
pub fn notify(app: &AppHandle, text: &str) {
    if let Some(tray) = app.tray_by_id(ID) {
        let text = text.to_owned();
        let _ = tray.with_inner_tray_icon(move |icon| {
            let _ = toast::show(icon.window_handle(), "VIRO", &text);
        });
    }
}
