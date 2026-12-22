//! The two entries VIRO makes in Windows for itself. They are changes like any
//! other, with a review, a place in the history and an undo.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::engine::steps_to;
use crate::error::{Result, ViroError};
use crate::resource::{Reading, Resource, Scope, System, Target, Value};

/// It names an entry and nothing else. The code that calls Windows fills in the
/// path of the running program, so this can never start another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Own {
    /// Windows starts VIRO when this person signs in.
    Startup,
    /// A scheduled task that cleans memory without a Windows prompt.
    MemoryTask,
}

/// One entry as the interface shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct OwnEntry {
    pub entry: Own,
    pub subject: &'static str,
    pub enabled: bool,
    /// VIRO holds a change to it.
    pub changed: bool,
    /// Why it cannot be switched on here.
    pub problem: Option<ViroError>,
}

impl Own {
    pub const ALL: [Self; 2] = [Self::Startup, Self::MemoryTask];

    pub fn subject(self) -> &'static str {
        match self {
            Self::Startup => "viro:startup",
            Self::MemoryTask => "viro:memory-task",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Startup => "Start VIRO with Windows",
            Self::MemoryTask => "Clean memory without a prompt",
        }
    }

    pub fn scope(self) -> Scope {
        match self {
            Self::Startup => Scope::User,
            Self::MemoryTask => Scope::Machine,
        }
    }

    pub fn target(self, on: bool) -> Target {
        Target {
            resource: Resource::Own(self),
            value: Value::Flag(on),
            also: &[],
        }
    }

    pub fn is_on(self, system: &impl System) -> Result<bool> {
        match system.read(&Resource::Own(self))? {
            Reading::Value(value) => Ok(value == Value::Flag(true)),
            Reading::Unavailable(reason) => Err(ViroError::Unsupported { reason }),
        }
    }

    pub fn entry(self, system: &impl System, changed: bool) -> OwnEntry {
        OwnEntry {
            entry: self,
            subject: self.subject(),
            enabled: self.is_on(system) == Ok(true),
            changed,
            problem: steps_to(system, &[self.target(true)]).err(),
        }
    }
}

/// What the review shows, so it names what Windows will do.
impl fmt::Display for Own {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Startup => r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run\VIRO",
            Self::MemoryTask => {
                r"Scheduled task \VIRO Memory, which runs only VIRO's memory cleaning as SYSTEM"
            }
        })
    }
}
