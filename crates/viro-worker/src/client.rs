use std::fs::File;
use std::time::Duration;

use viro_core::error::{Result, ViroError};
use viro_core::protocol::{Request, Response, receive, send};
use viro_windows::{elevation::launch_elevated, pipe::PipeServer};

pub(crate) const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

/// The interface's connection to its elevated worker. Dropping it closes the
/// pipe, which ends the worker.
#[derive(Debug)]
pub struct WorkerClient {
    pipe: File,
}

impl WorkerClient {
    /// Shows the UAC prompt and blocks until the worker is ready.
    pub fn launch() -> Result<Self> {
        launch("worker").map(|pipe| Self { pipe })
    }

    pub fn call(&mut self, request: &Request) -> Result<Response> {
        send(&mut self.pipe, request).map_err(lost)?;
        receive(&mut self.pipe).map_err(lost)
    }
}

/// Starts VIRO as administrator in the given mode and waits until it connects.
pub(crate) fn launch(mode: &str) -> Result<File> {
    let program = std::env::current_exe().map_err(lost)?;
    let server = PipeServer::create()?;
    let process = launch_elevated(&program, &format!("{mode} --pipe {}", server.id()))?;
    server.accept(Some(&process), CONNECT_TIMEOUT)
}

pub(crate) fn lost(error: std::io::Error) -> ViroError {
    ViroError::WorkerUnavailable {
        reason: error.to_string(),
    }
}
