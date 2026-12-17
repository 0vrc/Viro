use viro_core::error::{Result, ViroError};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HRESULT, HSTRING, PCWSTR, w};

use crate::Context;
use crate::com::Apartment;

/// Opens a web page or a Windows page. Only addresses built into VIRO have the
/// `'static` lifetime this asks for.
pub fn open(address: &'static str) -> Result<()> {
    open_address(address)
}

pub(crate) fn open_address(address: &str) -> Result<()> {
    const ALLOWED: [&str; 4] = [
        "https://",
        "ms-settings:",
        "windowsdefender:",
        "ms-windows-store:",
    ];
    if !ALLOWED.iter().any(|start| address.starts_with(start)) {
        return Err(ViroError::Unknown { id: address.into() });
    }
    execute(&HSTRING::from(address)).context("open the page")
}

fn execute(target: &HSTRING) -> windows::core::Result<()> {
    let _com = Apartment::single();
    // SAFETY: every string outlives the call.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            target,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // The documentation defines values above 32 as success and the rest as
    // plain Windows error numbers.
    match result.0 as usize {
        33.. => Ok(()),
        error => Err(windows::core::Error::from(HRESULT::from_win32(
            error as u32,
        ))),
    }
}
