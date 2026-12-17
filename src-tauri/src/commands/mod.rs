//! Thin handlers. Each one runs the backend off the interface thread.

pub mod changes;
pub mod machine;
pub mod system;

use std::sync::Arc;

use tauri::State;
use viro_core::error::{Result, ViroError};

use crate::backend::Backend;

pub type SharedBackend<'a> = State<'a, Arc<Backend>>;

async fn run<T: Send + 'static>(
    backend: SharedBackend<'_>,
    work: impl FnOnce(&Backend) -> Result<T> + Send + 'static,
) -> Result<T> {
    let backend = Arc::clone(&backend);
    tauri::async_runtime::spawn_blocking(move || work(&backend))
        .await
        .map_err(|error| ViroError::Unsupported {
            reason: format!("VIRO failed inside: {error}"),
        })?
}
