use std::sync::PoisonError;

use tauri::State;
use viro_core::error::{Result, ViroError};
use viro_core::protocol::WorkerStatus;
use viro_worker::WorkerClient;

use crate::state::AppState;

/// Starts the elevated worker, or reports on the one already running.
#[tauri::command]
pub async fn start_worker(state: State<'_, AppState>) -> Result<WorkerStatus> {
    let worker = state.worker.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut worker = worker.lock().unwrap_or_else(PoisonError::into_inner);
        // A worker that timed out leaves a dead connection behind. Replace it.
        if let Some(Ok(status)) = worker.as_mut().map(WorkerClient::status) {
            return Ok(status);
        }
        *worker = None;
        let mut client = WorkerClient::launch()?;
        let status = client.status()?;
        *worker = Some(client);
        Ok(status)
    })
    .await
    .map_err(|error| ViroError::WorkerUnavailable {
        reason: error.to_string(),
    })?
}
