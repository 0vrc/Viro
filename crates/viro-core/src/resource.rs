//! The Windows settings VIRO can read and write, and the values they hold.

use std::borrow::Cow;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::own::Own;

pub type Text = Cow<'static, str>;

/// Which process may write a setting. User settings belong to the person at the
/// keyboard, even when someone else's password approved the elevated worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Scope {
    User,
    Machine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hive {
    CurrentUser,
    LocalMachine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Parameter {
    PointerAcceleration,
    StickyKeysShortcut,
    FilterKeysShortcut,
    ToggleKeysShortcut,
    KeyboardDelay,
    MenuDelay,
    Animations,
}

/// One setting. None of these can hold a command or a program to run.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Resource {
    Registry {
        hive: Hive,
        key: Text,
        name: Text,
    },
    /// One `name=value;` entry inside a registry string.
    RegistryField {
        hive: Hive,
        key: Text,
        name: Text,
        field: Text,
    },
    Service {
        name: Text,
    },
    ScheduledTask {
        path: Text,
    },
    /// A plugged-in power setting. `plan` is empty in the catalog and filled in
    /// with the active plan before use, so undo returns to the same plan.
    Power {
        plan: Option<u128>,
        group: u128,
        setting: u128,
    },
    PowerPlan,
    /// The plugged-in power mode of Windows 11.
    PowerMode,
    Parameter(Parameter),
    /// The hibernation file on the system drive.
    Hibernation,
    /// An advanced property of the network adapter in use. `key` is filled in
    /// with that adapter's registry key before use.
    Adapter {
        key: Option<Text>,
        property: Text,
    },
    /// A TCP setting of the network connection in use.
    Connection {
        id: Option<Text>,
        name: Text,
    },
    /// The DNS servers of the network connection in use.
    Dns {
        id: Option<Text>,
    },
    /// An entry VIRO makes for itself. It is there or it is not.
    Own(Own),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StartType {
    Automatic,
    AutomaticDelayed,
    Manual,
    Disabled,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Value {
    /// The setting does not exist, though the place that would hold it does.
    Absent,
    /// The registry key is missing too. Holds the deepest key that did exist, so
    /// undo can remove the keys VIRO had to create.
    KeyMissing(Text),
    Number(u32),
    Text(Text),
    Binary(Cow<'static, [u8]>),
    Flag(bool),
    Start(StartType),
    /// A power plan or power mode.
    Plan(u128),
    /// Whatever this PC's own default is. Resolved to a real value before use.
    SystemDefault,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub resource: Resource,
    pub value: Value,
    /// Other values that mean the same thing to Windows.
    pub also: &'static [Value],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading {
    Value(Value),
    /// The setting cannot exist on this PC.
    Unavailable(String),
}

/// The line between VIRO's logic and Windows.
pub trait System {
    /// Fills in the parts of a target that depend on this PC.
    fn resolve(&self, target: &Target) -> Result<Target>;
    fn read(&self, resource: &Resource) -> Result<Reading>;
    fn write(&self, resource: &Resource, value: &Value) -> Result<()>;
}

impl<T: System + ?Sized> System for Box<T> {
    fn resolve(&self, target: &Target) -> Result<Target> {
        (**self).resolve(target)
    }

    fn read(&self, resource: &Resource) -> Result<Reading> {
        (**self).read(resource)
    }

    fn write(&self, resource: &Resource, value: &Value) -> Result<()> {
        (**self).write(resource, value)
    }
}

impl Resource {
    pub fn scope(&self) -> Scope {
        match self {
            Self::Registry { hive, .. } | Self::RegistryField { hive, .. } => match hive {
                Hive::CurrentUser => Scope::User,
                Hive::LocalMachine => Scope::Machine,
            },
            Self::Parameter(_) => Scope::User,
            Self::Own(entry) => entry.scope(),
            Self::Service { .. }
            | Self::ScheduledTask { .. }
            | Self::Power { .. }
            | Self::PowerPlan
            | Self::PowerMode
            | Self::Hibernation
            | Self::Adapter { .. }
            | Self::Connection { .. }
            | Self::Dns { .. } => Scope::Machine,
        }
    }
}

impl Value {
    /// True when Windows would treat both the same.
    pub fn matches(&self, other: &Self) -> bool {
        self == other || (self.is_absent() && other.is_absent())
    }

    pub fn is_absent(&self) -> bool {
        matches!(self, Self::Absent | Self::KeyMissing(_))
    }
}

impl Target {
    pub fn accepts(&self, value: &Value) -> bool {
        self.value.matches(value) || self.also.iter().any(|other| other.matches(value))
    }
}

impl fmt::Display for Hive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::CurrentUser => "HKCU",
            Self::LocalMachine => "HKLM",
        })
    }
}

impl fmt::Display for Parameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::PointerAcceleration => "Pointer thresholds and acceleration",
            Self::StickyKeysShortcut => "Sticky Keys shortcut",
            Self::FilterKeysShortcut => "Filter Keys shortcut",
            Self::ToggleKeysShortcut => "Toggle Keys shortcut",
            Self::KeyboardDelay => "Keyboard repeat delay",
            Self::MenuDelay => "Menu delay in milliseconds",
            Self::Animations => "Animation effects",
        })
    }
}

impl fmt::Display for Resource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Registry { hive, key, name } if name.is_empty() => {
                write!(f, r"{hive}\{key}\(Default)")
            }
            Self::Registry { hive, key, name } => write!(f, r"{hive}\{key}\{name}"),
            Self::RegistryField {
                hive,
                key,
                name,
                field,
            } => write!(f, r"{hive}\{key}\{name} [{field}]"),
            Self::Service { name } => write!(f, "Service {name}"),
            Self::ScheduledTask { path } => write!(f, "Scheduled task {path}"),
            Self::Power { group, setting, .. } => {
                write!(f, "Power setting {} {}", guid(*group), guid(*setting))
            }
            Self::PowerPlan => f.write_str("Active power plan"),
            Self::PowerMode => f.write_str("Power mode while plugged in"),
            Self::Parameter(parameter) => parameter.fmt(f),
            Self::Hibernation => f.write_str("Hibernation file"),
            Self::Adapter { property, .. } => write!(f, "Network adapter property {property}"),
            Self::Connection { name, .. } => write!(f, "Network connection setting {name}"),
            Self::Dns { .. } => f.write_str("DNS servers"),
            Self::Own(entry) => entry.fmt(f),
        }
    }
}

impl fmt::Display for StartType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Automatic => "Automatic",
            Self::AutomaticDelayed => "Automatic, delayed",
            Self::Manual => "Manual",
            Self::Disabled => "Disabled",
        })
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absent | Self::KeyMissing(_) => f.write_str("not set"),
            Self::Number(number) => number.fmt(f),
            Self::Text(text) if text.is_empty() => f.write_str("empty"),
            Self::Text(text) => f.write_str(text),
            Self::Binary(bytes) => bytes.iter().try_for_each(|byte| write!(f, "{byte:02x}")),
            Self::Flag(true) => f.write_str("on"),
            Self::Flag(false) => f.write_str("off"),
            Self::Start(start) => start.fmt(f),
            Self::Plan(plan) => f.write_str(plan_name(*plan).unwrap_or(&guid(*plan))),
            Self::SystemDefault => f.write_str("this PC's default"),
        }
    }
}

fn plan_name(plan: u128) -> Option<&'static str> {
    match plan {
        0 | 0x381b4222_f694_41f0_9685_ff5bb260df2e => Some("Balanced"),
        0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c => Some("High performance"),
        0xa1841308_3541_4fab_bc81_f71556f20b4a => Some("Power saver"),
        0xe9a42b02_d5df_448d_aa00_03f14749eb61 => Some("Ultimate Performance"),
        0xded574b5_45a0_4f42_8737_46345c09c238 => Some("Best performance"),
        0x961cc777_2547_4f9d_8174_7d86181b8a7a => Some("Best power efficiency"),
        _ => None,
    }
}

pub fn guid(value: u128) -> String {
    let hex = format!("{value:032x}");
    [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ]
    .join("-")
}

pub fn parse_guid(text: &str) -> Option<u128> {
    let hex = text.trim_matches(['{', '}']).replace('-', "");
    (hex.len() == 32)
        .then(|| u128::from_str_radix(&hex, 16).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guid_text_round_trips() {
        let balanced = "381b4222-f694-41f0-9685-ff5bb260df2e";
        assert_eq!(guid(parse_guid(balanced).unwrap()), balanced);
        assert_eq!(parse_guid("{nonsense}"), None);
    }

    #[test]
    fn a_missing_key_means_the_same_as_a_missing_value() {
        assert!(Value::Absent.matches(&Value::KeyMissing("Software".into())));
        assert!(!Value::Absent.matches(&Value::Number(0)));
    }
}
