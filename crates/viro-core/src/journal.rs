//! The history file. One JSON record per line, only ever added to.
//!
//! Every change is written here, with the values it replaces, before Windows is
//! touched. Everything VIRO knows about its own changes is read back from it.

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{Result, ViroError};
use crate::resource::{Resource, Value};

const SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub resource: Resource,
    pub before: Value,
    pub after: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Set,
    Undo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Outcome {
    Verified,
    /// Nothing of this change remains.
    RolledBack {
        reason: String,
    },
    /// Some settings could not be put back. They are listed for the user.
    Incomplete {
        reason: String,
        left: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Started {
        action: Action,
        /// The tweak, game or startup item that changed.
        subject: String,
        title: String,
        choice: String,
        steps: Vec<Step>,
    },
    Finished {
        change: u64,
        outcome: Outcome,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    schema: u32,
    /// The line number. A `Started` record's number names the change.
    pub id: u64,
    /// Milliseconds since 1970, UTC.
    pub at: u64,
    pub event: Event,
}

/// A change and how it ended. No outcome means VIRO stopped part-way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub id: u64,
    pub at: u64,
    pub action: Action,
    pub subject: String,
    pub title: String,
    pub choice: String,
    pub steps: Vec<Step>,
    pub outcome: Option<Outcome>,
}

/// A setting VIRO has changed and not yet put back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub subject: String,
    pub title: String,
    /// The value before VIRO first touched it.
    pub original: Value,
    /// The value VIRO last wrote.
    pub written: Value,
    pub since: u64,
}

pub struct Journal {
    file: File,
    /// Held for as long as the journal is open. It is a separate file because a
    /// Windows lock on the history itself would also stop others reading it.
    _lock: File,
    changes: Vec<Change>,
    next: u64,
}

impl Journal {
    /// Opens the file and locks it, so two copies of VIRO cannot both write.
    pub fn open(path: &Path) -> Result<Self> {
        let lock = File::create(path.with_extension("lock")).map_err(history)?;
        lock.try_lock().map_err(|_| ViroError::History {
            reason: "another copy of VIRO is using it".into(),
        })?;
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(history)?;
        let mut text = Vec::new();
        file.read_to_end(&mut text).map_err(history)?;

        // A crash can leave half a line at the end. It was never acted on,
        // because VIRO waits for a record to be saved before changing anything.
        let complete = complete_lines(&text);
        if complete.len() < text.len() {
            file.set_len(complete.len() as u64).map_err(history)?;
            file.sync_all().map_err(history)?;
        }
        file.seek(SeekFrom::End(0)).map_err(history)?;

        let mut journal = Self {
            file,
            _lock: lock,
            changes: Vec::new(),
            next: 1,
        };
        for record in parse(complete)? {
            journal.next = record.id + 1;
            fold(&mut journal.changes, record);
        }
        Ok(journal)
    }

    /// Reads a history file that another process owns.
    pub fn read(path: &Path) -> Result<Vec<Change>> {
        let text = match std::fs::read(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(history(error)),
        };
        let mut changes = Vec::new();
        for record in parse(complete_lines(&text))? {
            fold(&mut changes, record);
        }
        Ok(changes)
    }

    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    /// Saves a record to disk before returning its number.
    pub fn append(&mut self, event: Event) -> Result<u64> {
        let record = Record {
            schema: SCHEMA,
            id: self.next,
            at: now(),
            event,
        };
        let mut line = serde_json::to_vec(&record).map_err(history)?;
        line.push(b'\n');
        self.file.write_all(&line).map_err(history)?;
        self.file.sync_data().map_err(history)?;
        self.next += 1;
        let id = record.id;
        fold(&mut self.changes, record);
        Ok(id)
    }
}

fn complete_lines(text: &[u8]) -> &[u8] {
    let end = text.iter().rposition(|byte| *byte == b'\n');
    &text[..end.map_or(0, |at| at + 1)]
}

fn parse(text: &[u8]) -> Result<Vec<Record>> {
    text.split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .enumerate()
        .map(|(index, line)| {
            let record: Record =
                serde_json::from_slice(line).map_err(|error| ViroError::History {
                    reason: format!("line {} is damaged: {error}", index + 1),
                })?;
            if record.schema > SCHEMA {
                return Err(ViroError::History {
                    reason: "it was written by a newer version of VIRO".into(),
                });
            }
            Ok(record)
        })
        .collect()
}

fn fold(changes: &mut Vec<Change>, record: Record) {
    match record.event {
        Event::Started {
            action,
            subject,
            title,
            choice,
            steps,
        } => changes.push(Change {
            id: record.id,
            at: record.at,
            action,
            subject,
            title,
            choice,
            steps,
            outcome: None,
        }),
        Event::Finished { change, outcome } => {
            if let Some(change) = changes.iter_mut().rfind(|candidate| candidate.id == change) {
                change.outcome = Some(outcome);
            }
        }
    }
}

/// Works out which settings VIRO still holds, from its history.
pub fn held(changes: &[Change]) -> HashMap<Resource, Held> {
    let mut held: HashMap<Resource, Held> = HashMap::new();
    for change in changes {
        if matches!(change.outcome, Some(Outcome::RolledBack { .. })) {
            continue;
        }
        for step in &change.steps {
            let original = held
                .get(&step.resource)
                .map_or_else(|| step.before.clone(), |held| held.original.clone());
            if step.after.matches(&original) && change.outcome == Some(Outcome::Verified) {
                held.remove(&step.resource);
            } else {
                held.insert(
                    step.resource.clone(),
                    Held {
                        subject: change.subject.clone(),
                        title: change.title.clone(),
                        original,
                        written: step.after.clone(),
                        since: change.at,
                    },
                );
            }
        }
    }
    held
}

/// Milliseconds since 1970, UTC.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn history(error: impl std::fmt::Display) -> ViroError {
    ViroError::History {
        reason: error.to_string(),
    }
}
