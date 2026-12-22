//! A dry run for development. VIRO reads the real PC and keeps every write in
//! memory, so the whole interface can be used without changing anything.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use viro_core::error::{Result, ViroError};
use viro_core::jobs::{Cleaned, Found, Jobs, Place, Tool, ToolResult};
use viro_core::measure::Capture;
use viro_core::memory::{Area, Emptied};
use viro_core::protocol::RestorePoint;
use viro_core::resource::{Reading, Resource, System, Target, Value};
use viro_windows::jobs::WindowsJobs;
use viro_windows::settings::Windows;

pub const VARIABLE: &str = "VIRO_DRY_RUN";

#[derive(Clone, Default)]
pub struct Sandbox(Arc<Mutex<HashMap<Resource, Value>>>);

impl System for Sandbox {
    fn resolve(&self, target: &Target) -> Result<Target> {
        match target.resource {
            // Windows refuses one of them to a program in the build folder.
            Resource::Own(_) => Ok(target.clone()),
            _ => Windows.resolve(target),
        }
    }

    fn read(&self, resource: &Resource) -> Result<Reading> {
        let written = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match written.get(resource) {
            Some(value) => Ok(Reading::Value(value.clone())),
            None => Windows.read(resource),
        }
    }

    fn write(&self, resource: &Resource, value: &Value) -> Result<()> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(resource.clone(), value.clone());
        Ok(())
    }
}

/// Looks for files like the real thing, and refuses everything that would
/// remove or repair something.
#[derive(Default)]
pub struct DryJobs(WindowsJobs);

impl Jobs for DryJobs {
    fn create_restore_point(&self) -> Result<RestorePoint> {
        Err(ViroError::Unsupported {
            reason: "A dry run makes no restore point".into(),
        })
    }

    fn run_tool(&self, _: Tool) -> Result<ToolResult> {
        refuse()
    }

    fn scan(&mut self, places: &[Place]) -> Result<Vec<Found>> {
        self.0.scan(places)
    }

    fn clean(&mut self, _: &[Place]) -> Result<Vec<Cleaned>> {
        refuse()
    }

    fn capture(&self, seconds: u32) -> Result<Vec<Capture>> {
        self.0.capture(seconds)
    }
}

/// Empties nothing. It takes a moment, and one area fails, so the interface can
/// show both.
pub fn empty(areas: &[Area]) -> Vec<Emptied> {
    std::thread::sleep(std::time::Duration::from_millis(300));
    areas
        .iter()
        .map(|&area| Emptied {
            area,
            problem: match area {
                Area::RegistryCache => refuse::<()>().err(),
                _ => None,
            },
        })
        .collect()
}

pub fn refuse<T>() -> Result<T> {
    Err(ViroError::Unsupported {
        reason: "A dry run does not do this".into(),
    })
}
