use std::io;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use viro_core::engine::Engine;
use viro_core::error::{Result, ViroError};
use viro_core::jobs::Jobs;
use viro_core::journal::Journal;
use viro_core::protocol::{Request, receive, send};
use viro_core::resource::System;
use viro_windows::{
    elevation::is_elevated, facts::facts, jobs::WindowsJobs, pipe, settings::Windows, storage,
};

use crate::Service;

const IDLE_LIMIT: Duration = Duration::from_secs(10 * 60);
const IDLE_CHECK: Duration = Duration::from_secs(15);

/// Serves one interface until it closes, or until nothing is asked for a while.
pub fn run(pipe_id: &str) -> Result<()> {
    if !is_elevated()? {
        return Err(ViroError::ElevationDeclined);
    }
    let mut pipe = pipe::connect(pipe_id)?;
    let mut service = service(Windows, WindowsJobs::default())?;
    let activity = Activity::default();
    activity.exit_when_idle();

    // The pipe handles one operation at a time, so a second thread waiting to
    // read would block every reply. Reading and replying stay in this loop.
    loop {
        activity.waiting();
        let request = match receive::<Request>(&mut pipe) {
            Ok(request) => request,
            Err(error) if interface_closed(&error) => return Ok(()),
            Err(error) => return Err(failed(error)),
        };
        activity.working();
        send(&mut pipe, &service.answer(&request)).map_err(failed)?;
    }
}

/// Opens the machine history, which also repairs an interrupted change.
pub fn service<S: System, J: Jobs>(system: S, jobs: J) -> Result<Service<S, J>> {
    let history = Journal::open(&storage::protect_machine_folder()?)?;
    let engine = Engine::open(system, history)?;
    Ok(Service::new(engine, facts(), jobs))
}

/// When the worker last became idle, or `None` while it handles a request.
#[derive(Clone, Default)]
struct Activity(Arc<Mutex<Option<Instant>>>);

impl Activity {
    fn waiting(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
    }

    fn working(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// Exits while holding the lock, so a request can never start mid-exit.
    fn exit_when_idle(&self) {
        let activity = self.clone();
        thread::spawn(move || {
            loop {
                thread::sleep(IDLE_CHECK);
                let idle_since = activity.0.lock().unwrap_or_else(PoisonError::into_inner);
                if idle_since.is_some_and(|since| since.elapsed() >= IDLE_LIMIT) {
                    std::process::exit(0);
                }
            }
        });
    }
}

pub(crate) fn interface_closed(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::BrokenPipe | io::ErrorKind::UnexpectedEof
    )
}

fn failed(error: io::Error) -> ViroError {
    ViroError::WorkerUnavailable {
        reason: error.to_string(),
    }
}
