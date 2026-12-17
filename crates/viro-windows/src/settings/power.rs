use viro_core::error::{Result, ViroError};
use viro_core::resource::{Reading, Value};
use windows::Win32::Foundation::RtlNtStatusToDosError;
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, HLOCAL, LocalFree, WIN32_ERROR,
};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::Win32::System::Power::{
    ACCESS_SCHEME, CallNtPowerInformation, GetPwrCapabilities, PowerEnumerate,
    PowerGetActiveScheme, PowerReadACDefaultIndex, PowerReadACValueIndex, PowerSetActiveScheme,
    PowerWriteACValueIndex, SYSTEM_POWER_CAPABILITIES, SystemReserveHiberFile,
};
use windows::core::{GUID, PCSTR, s, w};

use crate::{Context, check};

pub fn active_plan() -> Result<u128> {
    let mut plan = std::ptr::null_mut();
    // SAFETY: `plan` receives an allocation that is freed below.
    let error = unsafe { PowerGetActiveScheme(None, &mut plan) };
    check(error, "read the active power plan")?;
    // SAFETY: the call succeeded, so `plan` points to one GUID from LocalAlloc.
    let value = unsafe { *plan }.to_u128();
    // SAFETY: freed once, with the function the documentation asks for.
    unsafe { LocalFree(Some(HLOCAL(plan.cast()))) };
    Ok(value)
}

pub fn activate(plan: u128) -> Result<()> {
    // SAFETY: the GUID outlives the call.
    let error = unsafe { PowerSetActiveScheme(None, Some(&GUID::from_u128(plan))) };
    check(error, "change the power plan")
}

pub fn plans() -> Result<Vec<u128>> {
    let mut plans = Vec::new();
    loop {
        let mut plan = GUID::zeroed();
        let mut size = size_of::<GUID>() as u32;
        // SAFETY: the buffer is one GUID and `size` says so.
        let error = unsafe {
            PowerEnumerate(
                None,
                None,
                None,
                ACCESS_SCHEME,
                plans.len() as u32,
                Some((&raw mut plan).cast()),
                &mut size,
            )
        };
        if error == ERROR_NO_MORE_ITEMS {
            return Ok(plans);
        }
        check(error, "list the power plans")?;
        plans.push(plan.to_u128());
    }
}

pub fn read(plan: u128, group: u128, setting: u128) -> Result<Reading> {
    let mut value = 0;
    // SAFETY: the GUIDs outlive the call and `value` receives the result.
    let error = unsafe {
        PowerReadACValueIndex(
            None,
            Some(&GUID::from_u128(plan)),
            Some(&GUID::from_u128(group)),
            Some(&GUID::from_u128(setting)),
            &mut value,
        )
    };
    if error == ERROR_FILE_NOT_FOUND {
        return Ok(Reading::Unavailable(
            "This PC does not offer this power setting".into(),
        ));
    }
    check(error, "read a power setting")?;
    Ok(Reading::Value(Value::Number(value)))
}

pub fn write(plan: u128, group: u128, setting: u128, value: u32) -> Result<()> {
    // SAFETY: the GUIDs outlive the call.
    let error = unsafe {
        PowerWriteACValueIndex(
            None,
            &GUID::from_u128(plan),
            Some(&GUID::from_u128(group)),
            Some(&GUID::from_u128(setting)),
            value,
        )
    };
    check(error, "change a power setting")?;
    // Windows applies a changed value when its plan is activated again.
    if active_plan()? == plan {
        activate(plan)?;
    }
    Ok(())
}

/// The value Windows or the PC maker set for this plan.
pub fn default(plan: u128, group: u128, setting: u128) -> Result<u32> {
    let mut value = 0;
    // SAFETY: the GUIDs outlive the call and `value` receives the result.
    let error = unsafe {
        PowerReadACDefaultIndex(
            None,
            &GUID::from_u128(plan),
            Some(&GUID::from_u128(group)),
            &GUID::from_u128(setting),
            &mut value,
        )
    };
    if error == ERROR_FILE_NOT_FOUND.0 {
        return Err(ViroError::Unsupported {
            reason: "Windows has no default for this setting in this power plan".into(),
        });
    }
    check(WIN32_ERROR(error), "read a power default")?;
    Ok(value)
}

type GetMode = unsafe extern "system" fn(*mut GUID) -> u32;
type SetMode = unsafe extern "system" fn(*const GUID) -> u32;

pub fn read_mode() -> Result<Reading> {
    let Some(function) = power_function(s!("PowerGetUserConfiguredACPowerMode")) else {
        return Ok(Reading::Unavailable("Needs Windows 11".into()));
    };
    // SAFETY: the signature is the documented one for this function.
    let get: GetMode = unsafe { std::mem::transmute(function) };
    let mut mode = GUID::zeroed();
    // SAFETY: `mode` receives the result.
    let error = unsafe { get(&mut mode) };
    check(WIN32_ERROR(error), "read the power mode")?;
    Ok(Reading::Value(Value::Plan(mode.to_u128())))
}

pub fn write_mode(mode: u128) -> Result<()> {
    let function = power_function(s!("PowerSetUserConfiguredACPowerMode")).ok_or_else(|| {
        ViroError::Unsupported {
            reason: "Needs Windows 11".into(),
        }
    })?;
    // SAFETY: the signature is the documented one for this function.
    let set: SetMode = unsafe { std::mem::transmute(function) };
    // SAFETY: the GUID outlives the call.
    let error = unsafe { set(&GUID::from_u128(mode)) };
    check(WIN32_ERROR(error), "change the power mode")
}

pub fn read_hibernation() -> Result<Reading> {
    let mut capabilities = SYSTEM_POWER_CAPABILITIES::default();
    // SAFETY: `capabilities` receives the result.
    if !unsafe { GetPwrCapabilities(&mut capabilities) } {
        return Err(windows::core::Error::from_thread()).context("read the sleep states");
    }
    Ok(if capabilities.SystemS4 {
        Reading::Value(Value::Flag(capabilities.HiberFilePresent))
    } else {
        Reading::Unavailable("This PC cannot hibernate".into())
    })
}

/// Does what `powercfg /hibernate` does.
pub fn write_hibernation(on: bool) -> Result<()> {
    let reserve = u8::from(on);
    // SAFETY: this request takes one BOOLEAN and returns nothing.
    let status = unsafe {
        CallNtPowerInformation(
            SystemReserveHiberFile,
            Some((&raw const reserve).cast()),
            size_of::<u8>() as u32,
            None,
            0,
        )
    };
    // SAFETY: converts a number and touches no memory.
    check(
        WIN32_ERROR(unsafe { RtlNtStatusToDosError(status) }),
        "change hibernation",
    )
}

/// Windows 10 lacks the power mode functions, so a normal import would stop
/// VIRO from starting there.
fn power_function(name: PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
    // SAFETY: loads a Windows library from System32 only, and it stays loaded.
    unsafe {
        let library =
            LoadLibraryExW(w!("powrprof.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        GetProcAddress(library, name)
    }
}
