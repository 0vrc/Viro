#![forbid(unsafe_code)]

mod commands;
mod state;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .manage(state::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::system::app_info,
            commands::worker::start_worker,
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
        .expect("VIRO could not start its window");
}

/// Undoes every change VIRO made. The uninstaller runs this too. The journal
/// arrives in phase 2, and until then VIRO changes no Windows settings.
pub fn restore_all() {
    println!(
        "VIRO {} changes no Windows settings, so there is nothing to restore.",
        env!("CARGO_PKG_VERSION")
    );
}
