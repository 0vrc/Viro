use viro_core::engine::Engine;
use viro_core::error::Result;
use viro_core::facts::Facts;
use viro_core::plan::apply;
use viro_core::protocol::{Request, Response, RestorePoint, WorkerStatus};
use viro_core::resource::{Scope, System};

/// Everything the worker can do. It knows nothing about pipes or elevation, so
/// tests and dry runs use it directly.
pub struct Service<S> {
    engine: Engine<S>,
    facts: Facts,
    create_restore_point: fn() -> Result<RestorePoint>,
}

impl<S: System> Service<S> {
    pub fn new(
        engine: Engine<S>,
        facts: Facts,
        create_restore_point: fn() -> Result<RestorePoint>,
    ) -> Self {
        Self {
            engine,
            facts,
            create_restore_point,
        }
    }

    pub fn engine(&mut self) -> &mut Engine<S> {
        &mut self.engine
    }

    pub fn answer(&mut self, request: &Request) -> Response {
        match request {
            Request::Status => Response::Status(WorkerStatus {
                process_id: std::process::id(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
            }),
            Request::Apply(approved) => {
                apply(&mut self.engine, Scope::Machine, &self.facts, approved)
                    .map_or_else(Response::Failed, Response::Applied)
            }
            Request::CreateRestorePoint => {
                (self.create_restore_point)().map_or_else(Response::Failed, Response::RestorePoint)
            }
        }
    }
}
