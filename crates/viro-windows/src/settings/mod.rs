//! Reads and writes the real settings of this PC.

pub(crate) mod network;
pub mod own;
mod parameter;
mod power;
pub(crate) mod registry;
mod service;
mod task;

pub use power::plans;

use viro_core::error::{Result, ViroError};
use viro_core::resource::{Reading, Resource, System, Target, Value, parse_guid};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};
use windows::core::{PCWSTR, w};

#[derive(Debug, Clone, Copy, Default)]
pub struct Windows;

impl System for Windows {
    fn resolve(&self, target: &Target) -> Result<Target> {
        let mut target = target.clone();
        match &mut target.resource {
            Resource::Power {
                plan,
                group,
                setting,
            } => {
                let active = match *plan {
                    Some(plan) => plan,
                    None => power::active_plan()?,
                };
                *plan = Some(active);
                if target.value == Value::SystemDefault {
                    target.value = Value::Number(power::default(active, *group, *setting)?);
                }
            }
            Resource::Adapter { key, property } => {
                if key.is_none() {
                    *key = Some(network::adapter_key(network::active()?)?.into());
                }
                if let (Value::SystemDefault, Some(key)) = (&target.value, key) {
                    target.value = network::property_default(key, property)?;
                }
            }
            Resource::Connection { id, .. } | Resource::Dns { id } => {
                if id.is_none() {
                    *id = Some(network::active_text()?.into());
                }
            }
            Resource::Registry { .. }
            | Resource::RegistryField { .. }
            | Resource::Service { .. }
            | Resource::ScheduledTask { .. }
            | Resource::PowerPlan
            | Resource::PowerMode
            | Resource::Hibernation
            | Resource::Parameter(_) => {}
            Resource::Own(entry) => own::check(*entry, &target.value)?,
        }
        Ok(target)
    }

    fn read(&self, resource: &Resource) -> Result<Reading> {
        match resource {
            Resource::Registry { hive, key, name } => registry::read(*hive, key, name),
            Resource::RegistryField {
                hive,
                key,
                name,
                field,
            } => registry::read_field(*hive, key, name, field),
            Resource::Service { name } => service::read(name),
            Resource::ScheduledTask { path } => task::read(path),
            Resource::Power {
                plan: Some(plan),
                group,
                setting,
            } => power::read(*plan, *group, *setting),
            Resource::PowerPlan => {
                power::active_plan().map(|plan| Reading::Value(Value::Plan(plan)))
            }
            Resource::PowerMode => power::read_mode(),
            Resource::Hibernation => power::read_hibernation(),
            Resource::Parameter(parameter) => parameter::read(*parameter).map(Reading::Value),
            Resource::Adapter {
                key: Some(key),
                property,
            } => network::read_property(key, property),
            Resource::Connection { id: Some(id), name } => registry::read(
                viro_core::resource::Hive::LocalMachine,
                &network::connection_key(id),
                name,
            ),
            Resource::Dns { id: Some(id) } => network::read_dns(connection(id)?),
            Resource::Own(entry) => own::read(*entry),
            Resource::Power { plan: None, .. }
            | Resource::Adapter { key: None, .. }
            | Resource::Connection { id: None, .. }
            | Resource::Dns { id: None } => Err(unresolved(resource)),
        }
    }

    fn write(&self, resource: &Resource, value: &Value) -> Result<()> {
        match (resource, value) {
            (Resource::Registry { hive, key, name }, _) => registry::write(*hive, key, name, value),
            (
                Resource::RegistryField {
                    hive,
                    key,
                    name,
                    field,
                },
                _,
            ) => registry::write_field(*hive, key, name, field, value),
            (Resource::Service { name }, Value::Start(start)) => service::write(name, *start),
            (Resource::ScheduledTask { path }, Value::Flag(enabled)) => task::write(path, *enabled),
            (
                Resource::Power {
                    plan: Some(plan),
                    group,
                    setting,
                },
                Value::Number(number),
            ) => power::write(*plan, *group, *setting, *number),
            (Resource::PowerPlan, Value::Plan(plan)) => power::activate(*plan),
            (Resource::PowerMode, Value::Plan(mode)) => power::write_mode(*mode),
            (Resource::Hibernation, Value::Flag(on)) => power::write_hibernation(*on),
            (Resource::Parameter(parameter), _) => parameter::write(*parameter, value),
            (
                Resource::Adapter {
                    key: Some(key),
                    property,
                },
                _,
            ) => registry::write(
                viro_core::resource::Hive::LocalMachine,
                key,
                property,
                value,
            ),
            (Resource::Connection { id: Some(id), name }, _) => registry::write(
                viro_core::resource::Hive::LocalMachine,
                &network::connection_key(id),
                name,
                value,
            ),
            (Resource::Dns { id: Some(id) }, Value::Text(servers)) => {
                network::write_dns(connection(id)?, servers)
            }
            (Resource::Own(entry), Value::Flag(on)) => own::write(*entry, *on),
            _ => Err(ViroError::Unsupported {
                reason: format!("{resource} cannot hold \"{value}\""),
            }),
        }
    }
}

fn connection(id: &str) -> Result<u128> {
    parse_guid(id).ok_or_else(|| ViroError::Unknown { id: id.to_owned() })
}

fn unresolved(resource: &Resource) -> ViroError {
    ViroError::Unsupported {
        reason: format!("{resource} was not matched to this PC"),
    }
}

/// Tells open windows that settings changed, so most take effect at once.
pub fn announce() {
    for area in [w!("TraySettings"), w!("ImmersiveColorSet"), PCWSTR::null()] {
        // SAFETY: the string is static. Windows that hang are skipped.
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                WPARAM(0),
                LPARAM(area.as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                100,
                None,
            )
        };
    }
}
