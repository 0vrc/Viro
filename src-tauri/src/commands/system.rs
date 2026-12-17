use serde::Serialize;

use viro_core::catalog;
use viro_core::error::{Result, ViroError};
use viro_core::tweak::Evidence;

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

/// The interface names the tweak, and the address comes from the catalog.
#[tauri::command]
pub async fn open_source(tweak: String) -> Result<()> {
    match catalog::find(&tweak).map(|tweak| tweak.evidence) {
        Some(Evidence::Documented(address) | Evidence::Community(address)) => {
            viro_windows::shell::open(address)
        }
        _ => Err(ViroError::Unknown { id: tweak }),
    }
}
