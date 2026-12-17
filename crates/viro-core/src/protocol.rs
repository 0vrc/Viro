//! Messages between the interface and the elevated worker.
//!
//! Requests name things from VIRO's own catalog. They must never carry a
//! registry path, a command or a raw value, because any program running as the
//! same user could try to send one.

use std::io::{self, Read, Write};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::error::ViroError;
use crate::jobs::{Cleaned, Found, Place, Tool, ToolResult};
use crate::journal::Outcome;
use crate::measure::Capture;
use crate::plan::Approved;

const MAX_MESSAGE_BYTES: u32 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Request {
    Status,
    Apply(Approved),
    CreateRestorePoint,
    Run(Tool),
    Scan(Vec<Place>),
    Clean(Vec<Place>),
    Capture { seconds: u32 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Response {
    Status(WorkerStatus),
    Applied(Outcome),
    RestorePoint(RestorePoint),
    Ran(ToolResult),
    Found(Vec<Found>),
    Cleaned(Vec<Cleaned>),
    Captured(Vec<Capture>),
    Failed(ViroError),
}

/// What a request to protect this PC led to. Windows makes at most one restore
/// point a day on request and reports success either way, so VIRO checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum RestorePoint {
    Created,
    /// Windows kept one it made in the last day.
    AlreadyRecent,
    /// System Protection is turned off.
    TurnedOff,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct WorkerStatus {
    pub process_id: u32,
    pub version: String,
}

/// Writes one message as a little-endian `u32` length followed by JSON.
pub fn send<T: Serialize>(writer: &mut impl Write, message: &T) -> io::Result<()> {
    let body = serde_json::to_vec(message)?;
    let length = u32::try_from(body.len())
        .ok()
        .filter(|length| *length <= MAX_MESSAGE_BYTES)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "message too large"))?;
    let mut frame = Vec::with_capacity(body.len() + 4);
    frame.extend_from_slice(&length.to_le_bytes());
    frame.extend_from_slice(&body);
    writer.write_all(&frame)
}

pub fn receive<T: DeserializeOwned>(reader: &mut impl Read) -> io::Result<T> {
    let mut length = [0; 4];
    reader.read_exact(&mut length)?;
    let length = u32::from_le_bytes(length);
    if length > MAX_MESSAGE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "message too large",
        ));
    }
    let mut body = vec![0; length as usize];
    reader.read_exact(&mut body)?;
    Ok(serde_json::from_slice(&body)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_survive_the_wire_in_order() {
        let mut wire = Vec::new();
        let status = Response::Status(WorkerStatus {
            process_id: 42,
            version: "1.2.3".into(),
        });
        send(&mut wire, &Request::Status).unwrap();
        send(&mut wire, &status).unwrap();

        let mut reader = wire.as_slice();
        assert_eq!(receive::<Request>(&mut reader).unwrap(), Request::Status);
        assert_eq!(receive::<Response>(&mut reader).unwrap(), status);
    }

    #[test]
    fn oversized_length_is_refused_before_allocating() {
        let error = receive::<Request>(&mut u32::MAX.to_le_bytes().as_slice()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn truncated_and_unknown_messages_are_errors() {
        let mut wire = Vec::new();
        send(&mut wire, &Request::Status).unwrap();
        wire.pop();
        assert!(receive::<Request>(&mut wire.as_slice()).is_err());

        let mut unknown = Vec::new();
        send(&mut unknown, &serde_json::json!({ "runCommand": "calc" })).unwrap();
        assert!(receive::<Request>(&mut unknown.as_slice()).is_err());
    }
}
