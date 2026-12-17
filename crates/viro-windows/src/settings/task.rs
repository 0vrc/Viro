use viro_core::error::{Result, ViroError};
use viro_core::resource::{Reading, Value};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::TaskScheduler::{IRegisteredTask, ITaskService, TaskScheduler};
use windows::Win32::System::Variant::VARIANT;
use windows::core::BSTR;

use crate::Context;
use crate::com::Apartment;
use crate::settings::registry::is_missing;

/// `None` when this PC has no such task.
fn open(path: &str) -> Result<Option<IRegisteredTask>> {
    const ACTION: &str = "read a scheduled task";
    // SAFETY: the caller keeps a COM apartment for as long as it uses the task.
    let service: ITaskService =
        unsafe { CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER) }.context(ACTION)?;
    let local = VARIANT::default();
    // SAFETY: empty arguments mean this PC and the current user.
    unsafe { service.Connect(&local, &local, &local, &local) }.context(ACTION)?;
    // SAFETY: the service is connected and the strings outlive the calls.
    let task = unsafe {
        service
            .GetFolder(&BSTR::from(r"\"))
            .and_then(|root| root.GetTask(&BSTR::from(path)))
    };
    match task {
        Ok(task) => Ok(Some(task)),
        Err(error) if is_missing(&error) => Ok(None),
        Err(error) => Err(error).context(ACTION),
    }
}

pub fn read(path: &str) -> Result<Reading> {
    let _com = Apartment::multi();
    let Some(task) = open(path)? else {
        return Ok(Reading::Unavailable(
            "This PC does not have this scheduled task".into(),
        ));
    };
    // SAFETY: the task is a live COM object.
    let enabled = unsafe { task.Enabled() }.context("read a scheduled task")?;
    Ok(Reading::Value(Value::Flag(enabled.as_bool())))
}

pub fn write(path: &str, enabled: bool) -> Result<()> {
    let _com = Apartment::multi();
    let task = open(path)?.ok_or_else(|| ViroError::Unsupported {
        reason: "This PC does not have this scheduled task".into(),
    })?;
    // SAFETY: the task is a live COM object.
    unsafe { task.SetEnabled(enabled.into()) }.context("change a scheduled task")
}
