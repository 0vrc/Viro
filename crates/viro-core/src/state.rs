//! What each tweak is set to on this PC, and what VIRO did to it.

use std::collections::HashMap;

use serde::Serialize;

use crate::catalog;
use crate::error::Result;
use crate::facts::Facts;
use crate::journal::{Change, Held, Outcome, held};
use crate::plan::{Histories, blocked};
use crate::resource::{Reading, Resource, System, Value};
use crate::tweak::{Restart, Tweak};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export, export_to = "../../../src/lib/generated/"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Current {
    Choice {
        id: &'static str,
    },
    /// Set to something that is none of the choices.
    Custom,
    Unavailable {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export, export_to = "../../../src/lib/generated/"))]
pub struct Setting {
    pub location: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export, export_to = "../../../src/lib/generated/"))]
#[serde(rename_all = "camelCase")]
pub struct TweakState {
    pub id: &'static str,
    pub current: Current,
    pub settings: Vec<Setting>,
    /// Present while VIRO holds a change to this tweak.
    pub changed: Option<Changed>,
    pub restart_pending: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export, export_to = "../../../src/lib/generated/"))]
#[serde(rename_all = "camelCase")]
pub struct Changed {
    /// The choice in place before VIRO. `None` when it was none of them.
    pub before: Option<&'static str>,
    /// Something other than VIRO has changed the setting since.
    pub drifted: bool,
}

/// When parts of Windows last started, in milliseconds since 1970.
#[derive(Debug, Clone, Copy, Default)]
pub struct Started {
    pub windows: u64,
    pub explorer: u64,
}

pub fn states(
    system: &impl System,
    facts: &Facts,
    started: Started,
    histories: Histories,
) -> Vec<TweakState> {
    let (user, machine) = (held(histories.user), held(histories.machine));
    catalog::tweaks()
        .map(|tweak| {
            let scope = tweak.scope();
            let held = match scope {
                crate::resource::Scope::User => &user,
                crate::resource::Scope::Machine => &machine,
            };
            state(tweak, system, facts, held).map_or_else(
                |error| unavailable(tweak, error.to_string()),
                |state| TweakState {
                    restart_pending: restart_pending(tweak, histories.of(scope), started),
                    ..state
                },
            )
        })
        .collect()
}

fn state(
    tweak: &Tweak,
    system: &impl System,
    facts: &Facts,
    held: &HashMap<Resource, Held>,
) -> Result<TweakState> {
    if let Some(reason) = blocked(tweak, system, facts)? {
        return Ok(unavailable(tweak, reason));
    }
    let mut values = HashMap::new();
    let mut settings = Vec::new();
    for target in tweak.choices[0].targets {
        let resource = system.resolve(target)?.resource;
        let value = match system.read(&resource)? {
            Reading::Value(value) => value,
            Reading::Unavailable(reason) => return Ok(unavailable(tweak, reason)),
        };
        settings.push(Setting {
            location: resource.to_string(),
            value: value.to_string(),
        });
        values.insert(resource, value);
    }
    let current = match choice_for(tweak, system, &values)? {
        Some(id) => Current::Choice { id },
        None => Current::Custom,
    };

    let ours: Vec<(&Resource, &Held)> = held
        .iter()
        .filter(|(_, held)| held.subject == tweak.id)
        .collect();
    let changed = if ours.is_empty() {
        None
    } else {
        let drifted = ours.iter().any(|(resource, held)| {
            values
                .get(*resource)
                .is_some_and(|value| !value.matches(&held.written))
        });
        let mut before = values;
        for (resource, held) in ours {
            before.insert(resource.clone(), held.original.clone());
        }
        Some(Changed {
            before: choice_for(tweak, system, &before)?,
            drifted,
        })
    };
    Ok(TweakState {
        id: tweak.id,
        current,
        settings,
        changed,
        restart_pending: false,
    })
}

/// The choice these values amount to. The Windows default wins when two choices
/// mean the same on this PC.
fn choice_for(
    tweak: &Tweak,
    system: &impl System,
    values: &HashMap<Resource, Value>,
) -> Result<Option<&'static str>> {
    let mut found = None;
    for choice in tweak.choices {
        let mut matches = true;
        for target in choice.targets {
            let target = system.resolve(target)?;
            matches &= values
                .get(&target.resource)
                .is_some_and(|value| target.accepts(value));
        }
        if matches && (found.is_none() || choice.id == tweak.windows_default) {
            found = Some(choice.id);
        }
    }
    Ok(found)
}

fn restart_pending(tweak: &Tweak, changes: &[Change], started: Started) -> bool {
    let since = match tweak.restart {
        Restart::None => return false,
        Restart::Explorer | Restart::SignOut => started.explorer,
        Restart::Reboot => started.windows,
    };
    changes
        .iter()
        .rfind(|change| change.subject == tweak.id && change.outcome == Some(Outcome::Verified))
        .is_some_and(|change| change.at > since)
}

fn unavailable(tweak: &Tweak, reason: String) -> TweakState {
    TweakState {
        id: tweak.id,
        current: Current::Unavailable { reason },
        settings: Vec::new(),
        changed: None,
        restart_pending: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use crate::journal::{Action, Step};
    use crate::resource::Hive;

    fn hidden_files() -> Resource {
        Resource::Registry {
            hive: Hive::CurrentUser,
            key: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced".into(),
            name: "Hidden".into(),
        }
    }

    fn state_of(fake: &Fake, changes: &[Change], started: Started) -> TweakState {
        let facts = Facts {
            build: 26100,
            ..Facts::default()
        };
        let histories = Histories {
            user: changes,
            machine: &[],
        };
        states(fake, &facts, started, histories)
            .into_iter()
            .find(|state| state.id == "interface.hidden-files")
            .unwrap()
    }

    fn shown_by_viro() -> Change {
        Change {
            id: 1,
            at: 1_000,
            action: Action::Set,
            subject: "interface.hidden-files".into(),
            title: "Hidden files".into(),
            choice: "Show".into(),
            steps: vec![Step {
                resource: hidden_files(),
                before: Value::Absent,
                after: Value::Number(1),
            }],
            outcome: Some(Outcome::Verified),
        }
    }

    #[test]
    fn a_missing_value_reads_as_the_windows_default() {
        let state = state_of(&Fake::default(), &[], Started::default());
        assert_eq!(state.current, Current::Choice { id: "hide" });
        assert_eq!(state.changed, None);
        assert_eq!(state.settings[0].value, "not set");
    }

    #[test]
    fn an_unexpected_value_reads_as_custom() {
        let fake = Fake::default();
        fake.set(hidden_files(), Value::Number(7));
        assert_eq!(
            state_of(&fake, &[], Started::default()).current,
            Current::Custom
        );
    }

    #[test]
    fn a_change_remembers_what_was_there_before() {
        let fake = Fake::default();
        fake.set(hidden_files(), Value::Number(1));
        let state = state_of(&fake, &[shown_by_viro()], Started::default());
        assert_eq!(state.current, Current::Choice { id: "show" });
        assert_eq!(
            state.changed,
            Some(Changed {
                before: Some("hide"),
                drifted: false,
            })
        );
    }

    #[test]
    fn a_later_change_by_something_else_is_noticed() {
        let fake = Fake::default();
        fake.set(hidden_files(), Value::Number(2));
        let state = state_of(&fake, &[shown_by_viro()], Started::default());
        assert!(state.changed.unwrap().drifted);
    }

    #[test]
    fn a_restart_is_pending_until_explorer_starts_again() {
        let fake = Fake::default();
        fake.set(hidden_files(), Value::Number(1));
        let pending = |explorer| {
            let started = Started {
                windows: 0,
                explorer,
            };
            state_of(&fake, &[shown_by_viro()], started).restart_pending
        };
        assert!(pending(500));
        assert!(!pending(2_000));
    }
}
