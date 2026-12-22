use viro_core::error::{Result, ViroError};
use viro_core::resource::{Reading, Value};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::TaskScheduler::{
    IRegisteredTask, ITaskFolder, ITaskService, TaskScheduler,
};
use windows::Win32::System::Variant::VARIANT;
use windows::core::BSTR;

use crate::Context;
use crate::com::Apartment;
use crate::settings::registry::is_missing;

/// The folder that holds every other one. The caller keeps a COM apartment for
/// as long as it uses the folder or a task from it.
pub fn root() -> Result<ITaskFolder> {
    const ACTION: &str = "open the Task Scheduler";
    // SAFETY: the caller keeps the COM apartment.
    let service: ITaskService =
        unsafe { CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER) }.context(ACTION)?;
    let local = VARIANT::default();
    // SAFETY: empty arguments mean this PC and the current user.
    unsafe { service.Connect(&local, &local, &local, &local) }.context(ACTION)?;
    // SAFETY: the service is connected and the string outlives the call.
    unsafe { service.GetFolder(&BSTR::from(r"\")) }.context(ACTION)
}

/// `None` when this PC has no such task. The caller keeps a COM apartment for
/// as long as it uses the task.
pub fn open(path: &str) -> Result<Option<IRegisteredTask>> {
    const ACTION: &str = "read a scheduled task";
    // SAFETY: the string outlives the call.
    match unsafe { root()?.GetTask(&BSTR::from(path)) } {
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
