use std::ffi::c_void;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::path::Path;

use viro_core::error::{Result, ViroError};
use windows::Win32::Foundation::{ERROR_CANCELLED, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{HSTRING, PCWSTR, w};

use crate::{Context, process::Process};

pub fn is_elevated() -> Result<bool> {
    let mut token = HANDLE::default();
    // SAFETY: the pseudo handle is always valid and `token` receives the result.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }
        .context("read this process's access level")?;
    // SAFETY: OpenProcessToken succeeded, and nothing else closes this handle.
    let _owner = unsafe { OwnedHandle::from_raw_handle(token.0) };

    let mut elevation = TOKEN_ELEVATION::default();
    let mut written = 0;
    // SAFETY: the pointer and size describe `elevation`, which outlives the call.
    unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut elevation).cast::<c_void>()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut written,
        )
    }
    .context("read this process's access level")?;
    Ok(elevation.TokenIsElevated != 0)
}

/// Starts a program as administrator. Windows shows the UAC prompt, and this
/// blocks until the user answers it.
pub fn launch_elevated(program: &Path, arguments: &str) -> Result<Process> {
    let _com = ComApartment::enter();
    let program = HSTRING::from(program);
    let arguments = HSTRING::from(arguments);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(program.as_ptr()),
        lpParameters: PCWSTR(arguments.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: every pointer in `info` refers to a string that outlives the call.
    unsafe { ShellExecuteExW(&mut info) }.map_err(|error| {
        if error.code() == ERROR_CANCELLED.to_hresult() {
            ViroError::ElevationDeclined
        } else {
            ViroError::Windows {
                action: "start the administrator process".into(),
                code: error.code().0,
                message: error.message(),
            }
        }
    })?;
    if info.hProcess.is_invalid() {
        return Err(ViroError::WorkerUnavailable {
            reason: "Windows returned no process".into(),
        });
    }
    // SAFETY: SEE_MASK_NOCLOSEPROCESS gives this call ownership of the handle.
    Ok(unsafe { Process::from_handle(info.hProcess) })
}

/// The shell requires COM on the calling thread.
struct ComApartment(bool);

impl ComApartment {
    fn enter() -> Self {
        // SAFETY: balanced by CoUninitialize on drop, only when this succeeded.
        Self(
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }
                .is_ok(),
        )
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: matches the successful CoInitializeEx on this same thread.
            unsafe { CoUninitialize() };
        }
    }
}
