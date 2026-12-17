//! Programs that start with Windows. VIRO switches them off the way Task Manager
//! does, so both always agree and the program itself is not touched.

use serde::{Deserialize, Serialize};

use crate::error::{Result, ViroError};
use crate::journal::Step;
use crate::resource::{Hive, Reading, Resource, Scope, System, Value};

/// Where Windows finds the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum StartupSource {
    UserRun,
    UserFolder,
    /// A Store app. Its name is the package family and the task, with a
    /// backslash between them.
    StoreApp,
    MachineRun,
    /// The same list for 32-bit programs.
    MachineRun32,
    MachineFolder,
    Task,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct StartupItem {
    pub source: StartupSource,
    pub name: String,
}

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct StartupEntry {
    pub subject: String,
    pub item: StartupItem,
    pub title: String,
    /// What Windows runs. Empty for Store apps.
    pub command: String,
    /// What to know before switching it off.
    pub warning: Option<&'static str>,
    pub enabled: bool,
    /// VIRO holds a change to it.
    pub changed: bool,
}

const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const STORE_APPS: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";

/// Windows Security's icon. It belongs to a security feature.
const PROTECTED: &str = "SecurityHealth";

/// Task Manager's twelve bytes: a state, then the time it was switched off.
const ON: [u8; 12] = [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const OFF: [u8; 12] = [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// From the documented `StartupTaskState`.
mod store_state {
    pub const DISABLED_BY_USER: u32 = 1;
    pub const ENABLED: u32 = 2;
    pub const DISABLED_BY_POLICY: u32 = 3;
    pub const ENABLED_BY_POLICY: u32 = 4;
}

/// Programs whose absence weakens this PC or stops a game from starting.
pub fn warning(title: &str, command: &str) -> Option<&'static str> {
    const ANTIVIRUS: [&str; 12] = [
        "avast",
        "avg",
        "avira",
        "bitdefender",
        "eset",
        "f-secure",
        "kaspersky",
        "malwarebytes",
        "mcafee",
        "norton",
        "sophos",
        "trend micro",
    ];
    let names = |text: &str, name: &str| {
        text.to_lowercase()
            .split(['\\', ' ', '"', '_'])
            .any(|word| word == name || word.trim_start_matches("(x86)") == name)
            || (name.contains(' ') && text.to_lowercase().contains(name))
    };
    if ANTIVIRUS
        .iter()
        .any(|name| names(title, name) || names(command, name))
    {
        return Some("Part of your antivirus. Switching it off can leave this PC unprotected.");
    }
    (names(title, "vanguard") || names(command, "vanguard"))
        .then_some("Riot's games do not start until this is on again and the PC has restarted.")
}

impl StartupSource {
    /// The registry list this source reads its programs from.
    pub fn list(self) -> Option<(Hive, &'static str)> {
        match self {
            Self::UserRun => Some((Hive::CurrentUser, RUN)),
            Self::MachineRun => Some((Hive::LocalMachine, RUN)),
            Self::MachineRun32 => Some((Hive::LocalMachine, RUN32)),
            Self::StoreApp => Some((Hive::CurrentUser, STORE_APPS)),
            Self::UserFolder | Self::MachineFolder | Self::Task => None,
        }
    }
}

impl StartupItem {
    pub fn subject(&self) -> String {
        let source = match self.source {
            StartupSource::UserRun => "user-run",
            StartupSource::UserFolder => "user-folder",
            StartupSource::StoreApp => "store-app",
            StartupSource::MachineRun => "machine-run",
            StartupSource::MachineRun32 => "machine-run-32",
            StartupSource::MachineFolder => "machine-folder",
            StartupSource::Task => "task",
        };
        format!("startup:{source}:{}", self.name)
    }

    pub fn scope(&self) -> Scope {
        self.switch().scope()
    }

    /// VIRO leaves parts of Windows itself alone.
    pub fn is_protected(&self) -> bool {
        match self.source {
            // The name can come from a tampered interface. Anything but a plain
            // path could be another way to write a Windows task.
            StartupSource::Task => {
                let folder = self.name.split('\\').find(|part| !part.is_empty());
                folder.is_none_or(|folder| folder.eq_ignore_ascii_case("microsoft"))
                    || self.name.contains('/')
                    || self
                        .name
                        .split('\\')
                        .any(|part| part.trim_matches(['.', ' ']).is_empty() && !part.is_empty())
            }
            _ => self.name.eq_ignore_ascii_case(PROTECTED),
        }
    }

    /// The setting that turns this item on and off.
    fn switch(&self) -> Resource {
        let approved = |hive, list: &str| Resource::Registry {
            hive,
            key: format!(r"{APPROVED}\{list}").into(),
            name: self.name.clone().into(),
        };
        match self.source {
            StartupSource::UserRun => approved(Hive::CurrentUser, "Run"),
            StartupSource::UserFolder => approved(Hive::CurrentUser, "StartupFolder"),
            StartupSource::MachineRun => approved(Hive::LocalMachine, "Run"),
            StartupSource::MachineRun32 => approved(Hive::LocalMachine, "Run32"),
            StartupSource::MachineFolder => approved(Hive::LocalMachine, "StartupFolder"),
            StartupSource::StoreApp => Resource::Registry {
                hive: Hive::CurrentUser,
                key: format!(r"{STORE_APPS}\{}", self.name).into(),
                name: "State".into(),
            },
            StartupSource::Task => Resource::ScheduledTask {
                path: self.name.clone().into(),
            },
        }
    }

    pub fn is_enabled(&self, system: &impl System) -> Result<bool> {
        self.read(system).map(|(enabled, _)| enabled)
    }

    fn read(&self, system: &impl System) -> Result<(bool, Value)> {
        let value = match system.read(&self.switch())? {
            Reading::Value(value) => value,
            Reading::Unavailable(reason) => return Err(ViroError::Unsupported { reason }),
        };
        let enabled = match &value {
            Value::Flag(enabled) => *enabled,
            Value::Number(state) => match *state {
                store_state::DISABLED_BY_POLICY | store_state::ENABLED_BY_POLICY => {
                    return Err(unsupported("An organisation controls this app"));
                }
                state => state == store_state::ENABLED,
            },
            // Even numbers mean on. Windows also treats a missing value as on.
            Value::Binary(bytes) => bytes.first().is_none_or(|state| state % 2 == 0),
            value => value.is_absent() && self.source != StartupSource::StoreApp,
        };
        Ok((enabled, value))
    }

    /// The write that turns this item on or off, or none when it already is.
    pub fn steps(&self, enabled: bool, system: &impl System) -> Result<Vec<Step>> {
        if self.is_protected() {
            return Err(unsupported("This is part of Windows, so VIRO leaves it on"));
        }
        let (now, before) = self.read(system)?;
        if now == enabled {
            return Ok(Vec::new());
        }
        let after = match self.source {
            StartupSource::Task => Value::Flag(enabled),
            StartupSource::StoreApp => Value::Number(if enabled {
                store_state::ENABLED
            } else {
                store_state::DISABLED_BY_USER
            }),
            _ => Value::Binary(if enabled { &ON } else { &OFF }.as_slice().into()),
        };
        Ok(vec![Step {
            resource: self.switch(),
            before,
            after,
        }])
    }
}

fn unsupported(reason: &str) -> ViroError {
    ViroError::Unsupported {
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    fn item(source: StartupSource, name: &str) -> StartupItem {
        StartupItem {
            source,
            name: name.into(),
        }
    }

    #[test]
    fn no_spelling_of_a_windows_task_gets_through() {
        for name in [
            r"\Microsoft\Windows\Defrag\ScheduledDefrag",
            r"\MICROSOFT\Windows\Defrag\ScheduledDefrag",
            "/Microsoft/Windows/Defrag/ScheduledDefrag",
            r"\Vendor\..\Microsoft\Windows\Defrag\ScheduledDefrag",
            r"\.\Microsoft\Windows\Defrag\ScheduledDefrag",
            "",
        ] {
            assert!(item(StartupSource::Task, name).is_protected(), "{name}");
        }
        for name in [r"\Vendor\Update.Task", r"\Intel Extreme Tuning Utility"] {
            assert!(!item(StartupSource::Task, name).is_protected(), "{name}");
        }
    }

    #[test]
    fn a_program_without_a_record_is_on_and_is_switched_off_like_task_manager_does() {
        let fake = Fake::default();
        let discord = item(StartupSource::UserRun, "Discord");
        assert!(discord.is_enabled(&fake).unwrap());
        assert!(discord.steps(true, &fake).unwrap().is_empty());

        let steps = discord.steps(false, &fake).unwrap();
        assert_eq!(
            steps[0].resource.to_string(),
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run\Discord"
        );
        assert_eq!(steps[0].after.to_string(), "030000000000000000000000");
    }

    #[test]
    fn security_programs_carry_a_warning() {
        let folder = r"C:\Program Files\Bitdefender\Bitdefender Security\bdagent.exe";
        assert!(warning("Bdagent", folder).is_some());
        assert!(warning("Riot Vanguard", "").is_some());
        assert_eq!(warning("Discord", r"C:\Savgames\discord.exe"), None);
    }

    #[test]
    fn odd_states_mean_off() {
        let fake = Fake::default();
        let steam = item(StartupSource::MachineRun32, "Steam");
        for (state, expected) in [(2, true), (3, false), (6, true), (7, false)] {
            fake.set(steam.switch(), Value::Binary(vec![state, 0, 0, 0].into()));
            assert_eq!(steam.is_enabled(&fake).unwrap(), expected);
        }
        assert_eq!(steam.scope(), Scope::Machine);
    }

    #[test]
    fn parts_of_windows_cannot_be_switched_off() {
        let fake = Fake::default();
        for protected in [
            item(StartupSource::MachineRun, "SecurityHealth"),
            item(
                StartupSource::Task,
                r"\Microsoft\Windows\UpdateOrchestrator\Scan",
            ),
            item(StartupSource::Task, r"\\MICROSOFT\Windows\Defrag"),
        ] {
            assert!(protected.steps(false, &fake).is_err(), "{protected:?}");
        }
    }

    #[test]
    fn store_apps_under_policy_are_left_alone() {
        let fake = Fake::default();
        let app = item(StartupSource::StoreApp, r"Family_1\Task");
        fake.set(app.switch(), Value::Number(2));
        assert_eq!(app.steps(false, &fake).unwrap()[0].after, Value::Number(1));
        fake.set(app.switch(), Value::Number(4));
        assert!(app.steps(false, &fake).is_err());
    }
}
