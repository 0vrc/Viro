use viro_core::error::{Result, ViroError};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

use crate::com::Apartment;

/// Opens a web page or a Windows Settings page. Only addresses built into VIRO
/// have the `'static` lifetime this asks for.
pub fn open(address: &'static str) -> Result<()> {
    if !address.starts_with("https://") && !address.starts_with("ms-settings:") {
        return Err(ViroError::Unknown { id: address.into() });
    }
    let _com = Apartment::single();
    // SAFETY: every string outlives the call.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(address),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // The documentation defines values above 32 as success.
    if result.0 as usize > 32 {
        Ok(())
    } else {
        Err(ViroError::Unsupported {
            reason: "Windows could not open the page".into(),
        })
    }
}
