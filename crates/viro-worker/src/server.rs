use std::io;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use viro_core::error::{Result, ViroError};
use viro_core::protocol::{Request, Response, WorkerStatus, receive, send};
use viro_windows::{elevation::is_elevated, pipe};

const IDLE_LIMIT: Duration = Duration::from_secs(10 * 60);
const IDLE_CHECK: Duration = Duration::from_secs(15);

/// Serves one interface until it closes, or until nothing is asked for a while.
pub fn run(pipe_id: &str) -> Result<()> {
    if !is_elevated()? {
        return Err(ViroError::ElevationDeclined);
    }
    let mut pipe = pipe::connect(pipe_id)?;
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
        send(&mut pipe, &answer(&request)).map_err(failed)?;
    }
}

fn answer(request: &Request) -> Response {
    match request {
        Request::Status => Response::Status(WorkerStatus {
            process_id: std::process::id(),
            elevated: true,
            version: env!("CARGO_PKG_VERSION").to_owned(),
        }),
    }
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

fn interface_closed(error: &io::Error) -> bool {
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
