use std::os::windows::ffi::OsStrExt;

use serde::Deserialize;
use viro_core::error::{Result, ViroError};
use viro_core::protocol::RestorePoint;
use viro_core::resource::{Hive, Reading, Value};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::Win32::System::Restore::{
    BEGIN_SYSTEM_CHANGE, END_SYSTEM_CHANGE, MODIFY_SETTINGS, RESTOREPOINTINFO_EVENT_TYPE,
    RESTOREPOINTINFOW, STATEMGRSTATUS,
};
use windows::core::{BOOL, HRESULT, s, w};
use wmi::WMIConnection;

use crate::settings::registry;

type SetRestorePoint =
    unsafe extern "system" fn(*const RESTOREPOINTINFOW, *mut STATEMGRSTATUS) -> BOOL;

/// Asks Windows for a restore point and checks what really happened. Needs
/// administrator access.
pub fn create(description: &str) -> Result<RestorePoint> {
    if is_turned_off()? {
        return Ok(RestorePoint::TurnedOff);
    }
    let before = newest()?;
    let set = load()?;
    request(set, BEGIN_SYSTEM_CHANGE, 0, description)
        .and_then(|number| request(set, END_SYSTEM_CHANGE, number, description))?;
    let after = newest()?;
    match (before, after) {
        (_, None) => Err(failed("Windows did not keep the restore point")),
        (Some(before), Some(after)) if after <= before => Ok(RestorePoint::AlreadyRecent),
        _ => Ok(RestorePoint::Created),
    }
}

fn is_turned_off() -> Result<bool> {
    let key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore";
    let enabled = registry::read(Hive::LocalMachine, key, "RPSessionInterval")?;
    Ok(enabled != Reading::Value(Value::Number(1)))
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct SystemRestore {
    sequence_number: u32,
}

/// The number of the latest restore point. Windows counts them upwards.
fn newest() -> Result<Option<u32>> {
    let points: Vec<SystemRestore> = WMIConnection::with_namespace_path(r"ROOT\DEFAULT")
        .and_then(|connection| connection.query())
        .map_err(|error| failed(&error.to_string()))?;
    Ok(points.iter().map(|point| point.sequence_number).max())
}

/// Some editions of Windows do not have this library.
fn load() -> Result<SetRestorePoint> {
    // SAFETY: loads a Windows library from System32 only, and it stays loaded.
    // The signature is the documented one for this function.
    unsafe {
        LoadLibraryExW(w!("srclient.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
            .ok()
            .and_then(|library| GetProcAddress(library, s!("SRSetRestorePointW")))
            .map(|function| std::mem::transmute::<_, SetRestorePoint>(function))
            .ok_or_else(|| failed("this edition of Windows has no restore points"))
    }
}

fn request(
    set: SetRestorePoint,
    event: RESTOREPOINTINFO_EVENT_TYPE,
    number: i64,
    description: &str,
) -> Result<i64> {
    let mut info = RESTOREPOINTINFOW {
        dwEventType: event,
        dwRestorePtType: MODIFY_SETTINGS,
        llSequenceNumber: number,
        szDescription: [0; 256],
    };
    let text = std::ffi::OsStr::new(description).encode_wide().take(255);
    let mut buffer = [0; 256];
    for (slot, unit) in buffer.iter_mut().zip(text) {
        *slot = unit;
    }
    info.szDescription = buffer;
    let mut status = STATEMGRSTATUS::default();
    // SAFETY: both structures are complete and outlive the call.
    if unsafe { set(&info, &mut status) }.as_bool() {
        Ok(status.llSequenceNumber)
    } else {
        let code = status.nStatus;
        Err(ViroError::Windows {
            action: "create a restore point".into(),
            code: code.to_hresult().0,
            message: HRESULT::message(code.to_hresult()),
        })
    }
}

fn failed(reason: &str) -> ViroError {
    ViroError::Unsupported {
        reason: format!("No restore point was made: {reason}"),
    }
}
