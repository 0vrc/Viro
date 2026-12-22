//! The Memory page, and what VIRO does without its window.

use std::sync::Arc;

use tauri::State;
use viro_core::error::Result;
use viro_core::memory::{MemoryClean, MemorySettings, Trigger};
use viro_core::own::OwnEntry;

use super::{SharedBackend, run};
use crate::background::{Background, MemoryNow, MemoryView};

type SharedBackground<'a> = State<'a, Arc<Background>>;

#[tauri::command]
pub async fn get_memory_now(background: SharedBackground<'_>) -> Result<MemoryNow> {
    run(background, |background| background.now()).await
}

#[tauri::command]
pub async fn get_memory(background: SharedBackground<'_>) -> Result<MemoryView> {
    run(background, |background| Ok(background.view())).await
}

#[tauri::command]
pub async fn clean_memory(background: SharedBackground<'_>) -> Result<MemoryClean> {
    run(background, |background| background.clean(Trigger::Button)).await
}

/// Shows the Windows prompt, so a schedule can clean without one.
#[tauri::command]
pub async fn allow_memory(background: SharedBackground<'_>) -> Result<()> {
    run(background, |background| background.allow()).await
}

#[tauri::command]
pub async fn set_memory_settings(
    background: SharedBackground<'_>,
    settings: MemorySettings,
) -> Result<()> {
    run(background, |background| background.change(settings)).await
}

/// The page holds changes that are not applied yet, so closing only hides it.
#[tauri::command]
pub fn hold_window(background: SharedBackground<'_>, held: bool) {
    background.hold(held);
}

#[tauri::command]
pub async fn get_own_entries(backend: SharedBackend<'_>) -> Result<Vec<OwnEntry>> {
    run(backend, |backend| backend.own_entries()).await
}
