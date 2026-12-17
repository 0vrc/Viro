use std::fs::File;
use std::time::Duration;

use viro_core::error::{Result, ViroError};
use viro_core::protocol::{Request, Response, WorkerStatus, receive, send};
use viro_windows::{elevation::launch_elevated, pipe::PipeServer};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

/// The interface's connection to its elevated worker. Dropping it closes the
/// pipe, which ends the worker.
#[derive(Debug)]
pub struct WorkerClient {
    pipe: File,
}

impl WorkerClient {
    /// Shows the UAC prompt and blocks until the worker is ready.
    pub fn launch() -> Result<Self> {
        let program = std::env::current_exe().map_err(lost)?;
        let server = PipeServer::create()?;
        let arguments = format!("worker --pipe {}", server.id());
        let process = launch_elevated(&program, &arguments)?;
        let pipe = server.accept(&process, CONNECT_TIMEOUT)?;
        Ok(Self { pipe })
    }

    pub fn status(&mut self) -> Result<WorkerStatus> {
        match self.call(&Request::Status)? {
            Response::Status(status) => Ok(status),
        }
    }

    fn call(&mut self, request: &Request) -> Result<Response> {
        send(&mut self.pipe, request).map_err(lost)?;
        receive(&mut self.pipe).map_err(lost)
    }
}

fn lost(error: std::io::Error) -> ViroError {
    ViroError::WorkerUnavailable {
        reason: error.to_string(),
    }
}
