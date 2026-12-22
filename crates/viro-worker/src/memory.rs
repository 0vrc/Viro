//! The process that cleans memory and can do nothing else.
//!
//! It runs as administrator for as long as VIRO is open, or as SYSTEM from
//! VIRO's scheduled task, which anyone who is signed in can start. So the names
//! of the areas are all it understands.

use std::fs::File;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use viro_core::error::{Result, ViroError};
use viro_core::memory::{Area, Emptied};
use viro_core::protocol::{receive, send};
use viro_windows::pipe::{self, PipeServer};
use viro_windows::{memory, settings::own};

use crate::client::{CONNECT_TIMEOUT, launch, lost};
use crate::server::interface_closed;

/// Windows gives the scheduled task as long. A drive that does not answer must
/// not hold up every later clean.
const TIME_LIMIT: Duration = Duration::from_secs(5 * 60);

/// Serves one interface until it closes the connection.
pub fn run_memory(pipe_id: &str) -> Result<()> {
    let mut pipe = pipe::connect(pipe_id)?;
    loop {
        let areas: Vec<Area> = match receive(&mut pipe) {
            Ok(areas) => areas,
            Err(error) if interface_closed(&error) => return Ok(()),
            Err(error) => return Err(lost(error)),
        };
        let (done, wait) = mpsc::channel();
        thread::spawn(move || done.send(memory::empty(&areas)));
        let emptied = wait
            .recv_timeout(TIME_LIMIT)
            .map_err(|_| ViroError::WorkerUnavailable {
                reason: "Windows did not finish in five minutes".into(),
            })?;
        send(&mut pipe, &emptied).map_err(lost)?;
    }
}

/// The interface's connection to that process. Dropping it ends the process.
#[derive(Debug)]
pub struct MemoryClient {
    pipe: File,
}

impl MemoryClient {
    /// Shows the UAC prompt and blocks until the process is ready.
    pub fn launch() -> Result<Self> {
        launch("memory").map(|pipe| Self { pipe })
    }

    /// Shows no prompt. Windows ends this process after five minutes.
    pub fn start_task() -> Result<Self> {
        let server = PipeServer::create()?;
        own::start_memory_task(server.id())?;
        let pipe = server.accept(None, CONNECT_TIMEOUT)?;
        Ok(Self { pipe })
    }

    pub fn empty(&mut self, areas: &[Area]) -> Result<Vec<Emptied>> {
        send(&mut self.pipe, &areas).map_err(lost)?;
        receive(&mut self.pipe).map_err(lost)
    }
}
