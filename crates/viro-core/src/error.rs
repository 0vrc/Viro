use serde::{Deserialize, Serialize};

/// Every failure the interface can show. Each variant maps to one sentence and
/// one next step in `src/lib/errors.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export, export_to = "../../../src/lib/generated/"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ViroError {
    #[error("administrator access was declined")]
    ElevationDeclined,
    #[error("the administrator process is unavailable: {reason}")]
    WorkerUnavailable { reason: String },
    #[error("Windows error {code:#010x} while trying to {action}: {message}")]
    Windows {
        action: String,
        code: i32,
        message: String,
    },
    #[error("{id} is not something VIRO knows")]
    Unknown { id: String },
    #[error("{reason}")]
    Unsupported { reason: String },
    #[error("the settings changed after the review")]
    ChangedSinceReview,
    #[error("{location} did not keep the new value")]
    VerifyFailed { location: String },
    #[error("VIRO's history file could not be used: {reason}")]
    History { reason: String },
}

pub type Result<T> = std::result::Result<T, ViroError>;
