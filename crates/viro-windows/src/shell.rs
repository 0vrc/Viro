use viro_core::error::{Result, ViroError};
use viro_core::tweak::Tab;
use windows::Win32::UI::Shell::{
    FOLDERID_System, FOLDERID_Windows, QUERY_USER_NOTIFICATION_STATE, QUNS_BUSY,
    QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
    ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HRESULT, HSTRING, PCWSTR, w};

use crate::Context;
use crate::com::Apartment;
use crate::storage::known_folder;

/// Opens a web page or a Windows page. Only addresses built into VIRO have the
/// `'static` lifetime this asks for.
pub fn open(address: &'static str) -> Result<()> {
    open_address(address)
}

/// Opens the Windows tool where a person would make the same changes by hand.
pub fn open_tool(tab: Tab) -> Result<()> {
    let (folder, file) = match tab {
        Tab::Windows => return open("ms-settings:"),
        Tab::Registry => (&FOLDERID_Windows, "regedit.exe"),
        Tab::Policy => (&FOLDERID_System, "gpedit.msc"),
        Tab::Services => (&FOLDERID_System, "services.msc"),
    };
    let path = known_folder(folder)?.join(file);
    if !path.exists() {
        return Err(ViroError::Unsupported {
            reason: "This edition of Windows has no Group Policy editor. VIRO does not need it"
                .into(),
        });
    }
    execute(&HSTRING::from(path.as_path())).context("open the Windows tool")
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

/// A game or another program covers the whole screen.
pub fn is_full_screen() -> bool {
    // SAFETY: takes no pointers from here and returns a plain value.
    unsafe { SHQueryUserNotificationState() }.is_ok_and(covers_screen)
}

fn covers_screen(state: QUERY_USER_NOTIFICATION_STATE) -> bool {
    // QUNS_APP only says that a Store app is running, in a window or not.
    matches!(
        state,
        QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
    )
}

#[cfg(test)]
mod tests {
    use windows::Win32::UI::Shell::{
        QUNS_ACCEPTS_NOTIFICATIONS, QUNS_APP, QUNS_NOT_PRESENT, QUNS_QUIET_TIME,
    };

    use super::*;

    #[test]
    fn only_full_screen_and_presentations_cover_the_screen() {
        assert!(covers_screen(QUNS_BUSY));
        assert!(covers_screen(QUNS_RUNNING_D3D_FULL_SCREEN));
        assert!(covers_screen(QUNS_PRESENTATION_MODE));
        assert!(!covers_screen(QUNS_NOT_PRESENT));
        assert!(!covers_screen(QUNS_ACCEPTS_NOTIFICATIONS));
        assert!(!covers_screen(QUNS_QUIET_TIME));
        assert!(!covers_screen(QUNS_APP));
    }
}
