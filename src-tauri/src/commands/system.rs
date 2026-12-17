use serde::Serialize;

use super::SharedBackend;

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: &'static str,
    windows_build: u32,
    /// A development build that keeps every change in memory.
    dry_run: bool,
}

#[tauri::command]
pub fn app_info(backend: SharedBackend<'_>) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        windows_build: viro_windows::version::windows_build(),
        dry_run: backend.is_dry_run(),
    }
}
