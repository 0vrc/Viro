use std::sync::{Arc, Mutex};

use viro_worker::WorkerClient;

#[derive(Default)]
pub struct AppState {
    /// `None` until a change first needs administrator access.
    pub worker: Arc<Mutex<Option<WorkerClient>>>,
}
