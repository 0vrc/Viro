use serde::{Deserialize, Serialize};

/// Every failure the interface can show. Each variant maps to one sentence and
/// one next step in `src/lib/errors.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ViroError {
    #[error("administrator access was declined")]
    ElevationDeclined,
    #[error("the administrator process is unavailable: {reason}")]
    WorkerUnavailable { reason: String },
    // Windows ends its messages with a period, and the sentences around this add their own.
    #[error("Windows error {code:#010x} while trying to {action}: {}", .message.trim_end_matches(['.', ' ', '\r', '\n']))]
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

#[cfg(test)]
mod tests {
    use super::ViroError;

    #[test]
    fn a_windows_message_loses_its_own_period() {
        let error = ViroError::Windows {
            action: "write to the registry".into(),
            code: 0x8007_0005_u32 as i32,
            message: "Access is denied.\r\n".into(),
        };
        assert_eq!(
            error.to_string(),
            "Windows error 0x80070005 while trying to write to the registry: Access is denied"
        );
    }
}
