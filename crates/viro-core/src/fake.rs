//! An in-memory Windows that can stop working at any chosen moment.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use crate::error::{Result, ViroError};
use crate::resource::{Reading, Resource, System, Target, Value};

/// When the simulated process dies, counted in writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crash {
    Before(usize),
    After(usize),
}

#[derive(Clone, Default)]
pub struct Fake {
    values: Rc<RefCell<HashMap<Resource, Value>>>,
    crash: Rc<Cell<Option<Crash>>>,
    writes: Rc<Cell<usize>>,
    refuses: Rc<RefCell<Option<Resource>>>,
    ignores: Rc<RefCell<Option<Resource>>>,
}

impl Fake {
    pub fn set(&self, resource: Resource, value: Value) {
        self.values.borrow_mut().insert(resource, value);
    }

    pub fn get(&self, resource: &Resource) -> Value {
        self.values
            .borrow()
            .get(resource)
            .cloned()
            .unwrap_or(Value::Absent)
    }

    pub fn snapshot(&self) -> HashMap<Resource, Value> {
        self.values
            .borrow()
            .iter()
            .filter(|(_, value)| !value.is_absent())
            .map(|(resource, value)| (resource.clone(), value.clone()))
            .collect()
    }

    pub fn crash(&self, at: Crash) {
        self.writes.set(0);
        self.crash.set(Some(at));
    }

    pub fn revive(&self) {
        self.crash.set(None);
    }

    pub fn refuse(&self, resource: Resource) {
        *self.refuses.borrow_mut() = Some(resource);
    }

    /// Accepts writes to this setting and drops them, as Windows sometimes does.
    pub fn ignore(&self, resource: Resource) {
        *self.ignores.borrow_mut() = Some(resource);
    }
}

impl System for Fake {
    fn resolve(&self, target: &Target) -> Result<Target> {
        Ok(target.clone())
    }

    fn read(&self, resource: &Resource) -> Result<Reading> {
        Ok(Reading::Value(self.get(resource)))
    }

    fn write(&self, resource: &Resource, value: &Value) -> Result<()> {
        let write = self.writes.get() + 1;
        self.writes.set(write);
        assert!(self.crash.get() != Some(Crash::Before(write)), "crashed");
        if self.refuses.borrow().as_ref() == Some(resource) {
            return Err(ViroError::Unsupported {
                reason: "access denied".into(),
            });
        }
        if self.ignores.borrow().as_ref() != Some(resource) {
            self.set(resource.clone(), value.clone());
        }
        assert!(self.crash.get() != Some(Crash::After(write)), "crashed");
        Ok(())
    }
}
