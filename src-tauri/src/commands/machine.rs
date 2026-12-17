//! This PC: what it is, what runs on it, and work that cannot be undone.

use std::path::PathBuf;

use serde::Serialize;
use tauri::AppHandle;
use tauri::ipc::Channel;
use tauri_plugin_dialog::DialogExt;
use viro_core::apps::InstalledApp;
use viro_core::error::{Result, ViroError};
use viro_core::games::{self, Game};
use viro_core::jobs::{
    Cleaned, Found, PLACES, Place, PlaceInfo, TOOLS, Tool, ToolInfo, ToolResult,
};
use viro_core::measure::Capture;
use viro_core::profile_file::{self, Imported};
use viro_core::report::{Finding, Page, Report, findings};
use viro_core::startup::StartupEntry;
use viro_core::usage::Usage;

use super::{SharedBackend, run};
use viro_core::tweak::Tab;

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
pub struct Machine {
    report: Report,
    findings: Vec<Finding>,
}

/// Everything VIRO can do that has no undo.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
pub struct Maintenance {
    tools: &'static [ToolInfo],
    places: &'static [PlaceInfo],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
#[serde(rename_all = "camelCase")]
pub enum RecordingStage {
    /// Waiting for the person to switch to the game.
    Waiting,
    Recording,
}

#[tauri::command]
pub async fn get_machine(backend: SharedBackend<'_>) -> Result<Machine> {
    run(backend, |_| {
        let report = viro_windows::probe::report();
        Ok(Machine {
            findings: findings(&report),
            report,
        })
    })
    .await
}

#[tauri::command]
pub async fn get_usage(backend: SharedBackend<'_>) -> Result<Usage> {
    run(backend, |backend| backend.usage()).await
}

#[tauri::command]
pub async fn open_page(page: Page) -> Result<()> {
    viro_windows::shell::open(page.address())
}

#[tauri::command]
pub async fn open_windows_tool(tab: Tab) -> Result<()> {
    viro_windows::shell::open_tool(tab)
}

#[tauri::command]
pub fn get_maintenance() -> Maintenance {
    Maintenance {
        tools: TOOLS,
        places: PLACES,
    }
}

#[tauri::command]
pub async fn run_tool(backend: SharedBackend<'_>, tool: Tool) -> Result<ToolResult> {
    run(backend, move |backend| backend.run_tool(tool)).await
}

#[tauri::command]
pub async fn scan_places(backend: SharedBackend<'_>, places: Vec<Place>) -> Result<Vec<Found>> {
    run(backend, move |backend| backend.scan(&places)).await
}

#[tauri::command]
pub async fn clean_places(backend: SharedBackend<'_>, places: Vec<Place>) -> Result<Vec<Cleaned>> {
    run(backend, move |backend| backend.clean(&places)).await
}

#[tauri::command]
pub async fn get_apps(backend: SharedBackend<'_>) -> Result<Vec<InstalledApp>> {
    run(backend, |_| viro_windows::apps::installed()).await
}

#[tauri::command]
pub async fn remove_app(backend: SharedBackend<'_>, family: String) -> Result<()> {
    run(backend, move |backend| backend.remove_app(&family)).await
}

#[tauri::command]
pub async fn open_store_page(family: String) -> Result<()> {
    viro_windows::apps::open_store_page(&family)
}

#[tauri::command]
pub async fn get_startup(backend: SharedBackend<'_>) -> Result<Vec<StartupEntry>> {
    run(backend, |backend| backend.startup()).await
}

/// `added` are programs the person picked by hand earlier.
#[tauri::command]
pub async fn get_games(backend: SharedBackend<'_>, added: Vec<String>) -> Result<Vec<Game>> {
    run(backend, move |backend| backend.games(added)).await
}

/// `None` when the person closed the window.
#[tauri::command]
pub async fn pick_program(app: AppHandle, backend: SharedBackend<'_>) -> Result<Option<String>> {
    run(backend, move |_| {
        let Some(path) = chosen(
            app.dialog()
                .file()
                .add_filter("Programs", &["exe"])
                .blocking_pick_file(),
        )?
        else {
            return Ok(None);
        };
        let path = path.display().to_string();
        if games::is_program(&path) {
            Ok(Some(path))
        } else {
            Err(ViroError::Unsupported {
                reason: "Pick an .exe file on a drive of this PC".into(),
            })
        }
    })
    .await
}

/// True when the file was saved.
#[tauri::command]
pub async fn export_profile(
    app: AppHandle,
    backend: SharedBackend<'_>,
    name: String,
    choices: Vec<(String, String)>,
) -> Result<bool> {
    run(backend, move |_| {
        let text = profile_file::write(&name, choices)?;
        let file_name: String = name
            .chars()
            .map(|letter| {
                if letter.is_alphanumeric() {
                    letter
                } else {
                    '-'
                }
            })
            .collect();
        let dialog = app.dialog().file().add_filter("VIRO profile", &["json"]);
        let dialog = dialog.set_file_name(format!("{file_name}.json"));
        let Some(path) = chosen(dialog.blocking_save_file())? else {
            return Ok(false);
        };
        std::fs::write(path, text).map_err(file_error)?;
        Ok(true)
    })
    .await
}

#[tauri::command]
pub async fn import_profile(
    app: AppHandle,
    backend: SharedBackend<'_>,
) -> Result<Option<Imported>> {
    const MAX_BYTES: u64 = 256 * 1024;
    run(backend, move |_| {
        let dialog = app.dialog().file().add_filter("VIRO profile", &["json"]);
        let Some(path) = chosen(dialog.blocking_pick_file())? else {
            return Ok(None);
        };
        if std::fs::metadata(&path).map_err(file_error)?.len() > MAX_BYTES {
            return Err(ViroError::Unsupported {
                reason: "That file is too large to be a VIRO profile".into(),
            });
        }
        let text = std::fs::read_to_string(path).map_err(file_error)?;
        profile_file::read(&text).map(Some)
    })
    .await
}

#[tauri::command]
pub async fn record_frames(
    backend: SharedBackend<'_>,
    delay: u32,
    seconds: u32,
    stage: Channel<RecordingStage>,
) -> Result<Vec<Capture>> {
    run(backend, move |backend| {
        backend.record_frames(delay, seconds, |now| {
            let _ = stage.send(now);
        })
    })
    .await
}

fn chosen(path: Option<tauri_plugin_dialog::FilePath>) -> Result<Option<PathBuf>> {
    path.map(|path| path.into_path().map_err(file_error))
        .transpose()
}

fn file_error(error: impl std::fmt::Display) -> ViroError {
    ViroError::Unsupported {
        reason: format!("The file could not be used: {error}"),
    }
}
