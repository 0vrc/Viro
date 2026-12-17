use viro_core::engine::Engine;
use viro_core::error::ViroError;
use viro_core::facts::Facts;
use viro_core::jobs::{Jobs, Place};
use viro_core::plan::apply;
use viro_core::protocol::{Request, Response, WorkerStatus};
use viro_core::resource::{Scope, System};

/// Everything the worker can do. It knows nothing about pipes or elevation, so
/// tests and dry runs use it directly.
pub struct Service<S, J> {
    engine: Engine<S>,
    facts: Facts,
    jobs: J,
}

impl<S: System, J: Jobs> Service<S, J> {
    pub fn new(engine: Engine<S>, facts: Facts, jobs: J) -> Self {
        Self {
            engine,
            facts,
            jobs,
        }
    }

    pub fn engine(&mut self) -> &mut Engine<S> {
        &mut self.engine
    }

    pub fn answer(&mut self, request: &Request) -> Response {
        let answer = match request {
            Request::Status => Ok(Response::Status(WorkerStatus {
                process_id: std::process::id(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
            })),
            Request::Apply(approved) => {
                apply(&mut self.engine, Scope::Machine, &self.facts, approved)
                    .map(Response::Applied)
            }
            Request::CreateRestorePoint => {
                self.jobs.create_restore_point().map(Response::RestorePoint)
            }
            Request::Run(tool) if !tool.info().administrator => Err(wrong_process()),
            Request::Run(tool) => self.jobs.run_tool(*tool).map(Response::Ran),
            Request::Scan(places) | Request::Clean(places) if !all_machine(places) => {
                Err(wrong_process())
            }
            Request::Scan(places) => self.jobs.scan(places).map(Response::Found),
            Request::Clean(places) => self.jobs.clean(places).map(Response::Cleaned),
            Request::Capture { seconds } => self.jobs.capture(*seconds).map(Response::Captured),
        };
        answer.unwrap_or_else(Response::Failed)
    }
}

/// The administrator who approved the prompt may be another person, whose own
/// files must not be touched.
fn all_machine(places: &[Place]) -> bool {
    places.iter().all(|place| place.scope() == Scope::Machine)
}

fn wrong_process() -> ViroError {
    ViroError::Unsupported {
        reason: "This does not need administrator access".into(),
    }
}
