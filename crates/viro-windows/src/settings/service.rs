use viro_core::error::Result;
use viro_core::resource::{Reading, StartType, Value};
use windows::Win32::Foundation::ERROR_SERVICE_DOES_NOT_EXIST;
use windows::Win32::System::Services::{
    ChangeServiceConfig2W, ChangeServiceConfigW, CloseServiceHandle, ENUM_SERVICE_TYPE,
    OpenSCManagerW, OpenServiceW, QUERY_SERVICE_CONFIGW, QueryServiceConfig2W, QueryServiceConfigW,
    SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_AUTO_START, SERVICE_CHANGE_CONFIG,
    SERVICE_CONFIG_DELAYED_AUTO_START_INFO, SERVICE_DELAYED_AUTO_START_INFO, SERVICE_DEMAND_START,
    SERVICE_DISABLED, SERVICE_ERROR, SERVICE_NO_CHANGE, SERVICE_QUERY_CONFIG,
};
use windows::core::{HSTRING, PCWSTR};

use crate::Context;

const READ: &str = "read a service";
const WRITE: &str = "change a service";

struct Handle(SC_HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle is open and closed only here.
        let _ = unsafe { CloseServiceHandle(self.0) };
    }
}

/// `None` when this PC has no such service.
fn open(name: &str, access: u32, action: &str) -> Result<Option<Handle>> {
    // SAFETY: null names mean this PC and the active database.
    let manager = unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }
        .map(Handle)
        .context(action)?;
    // SAFETY: the manager is open and the name outlives the call.
    match unsafe { OpenServiceW(manager.0, &HSTRING::from(name), access) } {
        Ok(service) => Ok(Some(Handle(service))),
        Err(error) if error.code() == ERROR_SERVICE_DOES_NOT_EXIST.to_hresult() => Ok(None),
        Err(error) => Err(error).context(action),
    }
}

pub fn read(name: &str) -> Result<Reading> {
    let Some(service) = open(name, SERVICE_QUERY_CONFIG, READ)? else {
        return Ok(missing());
    };
    let mut size = 0;
    // SAFETY: an empty buffer only asks for the size, and the error is expected.
    let _ = unsafe { QueryServiceConfigW(service.0, None, 0, &mut size) };
    // Sized in u64 so the structure at the start is aligned.
    let mut buffer = vec![0u64; (size as usize).div_ceil(size_of::<u64>())];
    let config = buffer.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
    // SAFETY: the buffer is aligned and holds at least `size` bytes.
    unsafe { QueryServiceConfigW(service.0, Some(config), size, &mut size) }.context(READ)?;
    // SAFETY: the call filled the structure.
    let start = match unsafe { (*config).dwStartType } {
        SERVICE_AUTO_START if is_delayed(&service)? => StartType::AutomaticDelayed,
        SERVICE_AUTO_START => StartType::Automatic,
        SERVICE_DEMAND_START => StartType::Manual,
        SERVICE_DISABLED => StartType::Disabled,
        _ => {
            return Ok(Reading::Unavailable(
                "Windows needs this service to start".into(),
            ));
        }
    };
    Ok(Reading::Value(Value::Start(start)))
}

fn is_delayed(service: &Handle) -> Result<bool> {
    let mut buffer = [0u8; size_of::<SERVICE_DELAYED_AUTO_START_INFO>()];
    let mut size = 0;
    // SAFETY: the buffer is exactly one SERVICE_DELAYED_AUTO_START_INFO.
    unsafe {
        QueryServiceConfig2W(
            service.0,
            SERVICE_CONFIG_DELAYED_AUTO_START_INFO,
            Some(&mut buffer),
            &mut size,
        )
    }
    .context(READ)?;
    Ok(buffer.iter().any(|byte| *byte != 0))
}

pub fn write(name: &str, start: StartType) -> Result<()> {
    let Some(service) = open(name, SERVICE_CHANGE_CONFIG | SERVICE_QUERY_CONFIG, WRITE)? else {
        return Err(viro_core::error::ViroError::Unsupported {
            reason: MISSING.into(),
        });
    };
    let (kind, delayed) = match start {
        StartType::Automatic => (SERVICE_AUTO_START, false),
        StartType::AutomaticDelayed => (SERVICE_AUTO_START, true),
        StartType::Manual => (SERVICE_DEMAND_START, false),
        StartType::Disabled => (SERVICE_DISABLED, false),
    };
    // SAFETY: null strings and SERVICE_NO_CHANGE leave everything else alone.
    unsafe {
        ChangeServiceConfigW(
            service.0,
            ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
            kind,
            SERVICE_ERROR(SERVICE_NO_CHANGE),
            PCWSTR::null(),
            PCWSTR::null(),
            None,
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
        )
    }
    .context(WRITE)?;
    // Writing an unchanged flag would leave a registry value that undo cannot take away.
    if kind == SERVICE_AUTO_START && is_delayed(&service)? != delayed {
        let info = SERVICE_DELAYED_AUTO_START_INFO {
            fDelayedAutostart: delayed.into(),
        };
        // SAFETY: the structure matches the information level and outlives the call.
        unsafe {
            ChangeServiceConfig2W(
                service.0,
                SERVICE_CONFIG_DELAYED_AUTO_START_INFO,
                Some((&raw const info).cast()),
            )
        }
        .context(WRITE)?;
    }
    Ok(())
}

const MISSING: &str = "This PC does not have this service";

fn missing() -> Reading {
    Reading::Unavailable(MISSING.into())
}
