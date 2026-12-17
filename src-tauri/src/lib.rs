#![forbid(unsafe_code)]

mod backend;
mod commands;
#[cfg(debug_assertions)]
mod sandbox;

use std::sync::Arc;

use tauri::Manager;
use tauri_plugin_window_state::StateFlags;
use viro_core::error::{Result, ViroError};

use crate::backend::Backend;

pub fn run() -> Result<()> {
    let backend = Arc::new(Backend::new()?);
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .manage(backend)
        .invoke_handler(tauri::generate_handler![
            commands::system::app_info,
            commands::system::open_source,
            commands::changes::get_catalog,
            commands::changes::get_states,
            commands::changes::review_changes,
            commands::changes::apply_changes,
            commands::changes::get_history,
            commands::changes::create_restore_point,
            commands::changes::repair_changes,
            commands::machine::get_machine,
            commands::machine::get_usage,
            commands::machine::open_page,
            commands::machine::open_windows_tool,
            commands::machine::get_maintenance,
            commands::machine::run_tool,
            commands::machine::scan_places,
            commands::machine::clean_places,
            commands::machine::get_apps,
            commands::machine::remove_app,
            commands::machine::open_store_page,
            commands::machine::get_startup,
            commands::machine::get_games,
            commands::machine::pick_program,
            commands::machine::export_profile,
            commands::machine::import_profile,
            commands::machine::record_frames,
        ])
        .setup(|app| {
            let window = app
                .get_webview_window("main")
                .expect("tauri.conf.json defines the main window");
            // Cosmetic only. A refusal leaves the system's dark title bar.
            let _ = viro_windows::title_bar::paint_black(window.hwnd()?);
            window.show()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .map_err(|error| ViroError::Unsupported {
            reason: format!("VIRO could not open its window: {error}"),
        })
}

/// Undoes every change VIRO made. The uninstaller runs this too.
pub fn restore_all() -> Result<()> {
    let (total, left) = Backend::new()?.restore_all()?;
    if !left.is_empty() {
        return Err(ViroError::Unsupported {
            reason: format!("these changes could not be undone: {}", left.join(", ")),
        });
    }
    match total {
        0 => println!("VIRO holds no changes, so there is nothing to restore."),
        total => println!("VIRO restored {total} changes."),
    }
    Ok(())
}
