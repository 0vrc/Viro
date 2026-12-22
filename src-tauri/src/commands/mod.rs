//! Thin handlers. Each one runs the backend off the interface thread.

pub mod changes;
pub mod machine;
pub mod memory;
pub mod system;

use std::sync::Arc;

use tauri::State;
use viro_core::error::{Result, ViroError};

use crate::backend::Backend;

pub type SharedBackend<'a> = State<'a, Arc<Backend>>;

async fn run<S: Send + Sync + 'static, T: Send + 'static>(
    shared: State<'_, Arc<S>>,
    work: impl FnOnce(&Arc<S>) -> Result<T> + Send + 'static,
) -> Result<T> {
    let shared = Arc::clone(&shared);
    tauri::async_runtime::spawn_blocking(move || work(&shared))
        .await
        .map_err(|error| ViroError::Unsupported {
            reason: format!("VIRO failed inside: {error}"),
        })?
}
