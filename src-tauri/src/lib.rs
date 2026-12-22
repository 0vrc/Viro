#![forbid(unsafe_code)]

mod backend;
mod background;
mod commands;
#[cfg(debug_assertions)]
mod sandbox;
mod tray;
mod window;

use std::sync::Arc;

use tauri::{Manager, RunEvent};
use tauri_plugin_window_state::StateFlags;
use viro_core::error::{Result, ViroError};
use viro_core::mode::STARTUP;

use crate::backend::Backend;
use crate::background::Background;

/// `at_startup` means that Windows started VIRO, so nobody waits for a window.
pub fn run(at_startup: bool) -> Result<()> {
    let backend = Arc::new(Backend::new()?);
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, arguments, _| {
            if !arguments.iter().any(|argument| argument == STARTUP) {
                window::show(app);
            }
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .manage(Arc::clone(&backend))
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
            commands::memory::get_memory_now,
            commands::memory::get_memory,
            commands::memory::clean_memory,
            commands::memory::allow_memory,
            commands::memory::set_memory_settings,
            commands::memory::hold_window,
            commands::memory::get_own_entries,
            window::set_window_look,
        ])
        .setup(move |app| {
            let folder = if backend.is_dry_run() {
                std::env::temp_dir().join("viro-dry-run")
            } else {
                app.path().app_local_data_dir()?
            };
            let handle = app.handle().clone();
            let background = Background::start(backend, folder, move |text| {
                tray::notify(&handle, text);
            });
            app.manage(Arc::clone(&background));
            let hidden = at_startup && background.settings().start_in_tray;
            tray::create(app, background)?;
            if !hidden {
                window::open(app.handle())?;
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .map_err(|error| ViroError::Unsupported {
            reason: format!("VIRO could not open its window: {error}"),
        })?
        .run(|app, event| {
            // Without a code, the last window closed and nobody chose Exit.
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = event
                && app.state::<Arc<Background>>().settings().close_to_tray
            {
                api.prevent_exit();
            }
        });
    Ok(())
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
