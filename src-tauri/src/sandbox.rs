//! A dry run for development. VIRO reads the real PC and keeps every write in
//! memory, so the whole interface can be used without changing anything.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use viro_core::error::Result;
use viro_core::resource::{Reading, Resource, System, Target, Value};
use viro_windows::settings::Windows;

pub const VARIABLE: &str = "VIRO_DRY_RUN";

#[derive(Clone, Default)]
pub struct Sandbox(Arc<Mutex<HashMap<Resource, Value>>>);

impl System for Sandbox {
    fn resolve(&self, target: &Target) -> Result<Target> {
        Windows.resolve(target)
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
