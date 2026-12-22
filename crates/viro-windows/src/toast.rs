//! A Windows notification from VIRO's icon in the tray.

use std::ffi::c_void;

use viro_core::error::Result;
use windows::Win32::Foundation::{E_FAIL, HWND};
use windows::Win32::UI::Shell::{
    NIF_INFO, NIIF_NOSOUND, NIIF_RESPECT_QUIET_TIME, NIIF_USER, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};

use crate::Context;

/// `tray` is the handle of the window that owns the icon.
pub fn show(tray: *mut c_void, title: &str, text: &str) -> Result<()> {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: HWND(tray),
        uFlags: NIF_INFO,
        dwInfoFlags: NIIF_USER | NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME,
        ..Default::default()
    };
    copy_cut(title, &mut data.szInfoTitle);
    copy_cut(text, &mut data.szInfo);
    // The crate tray-icon does not say which number it gave the icon. It is a
    // small one, and this window owns no other icon.
    let shown = (1..=8).any(|id| {
        data.uID = id;
        // SAFETY: `data` is complete and outlives the call. Windows refuses a
        // window or a number that has no icon.
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) }.as_bool()
    });
    if shown {
        Ok(())
    } else {
        // This function leaves no error code behind.
        Err(windows::core::Error::from(E_FAIL)).context("show a notification")
    }
}

/// Fills a zeroed buffer with whole characters and leaves the closing zero.
fn copy_cut(text: &str, buffer: &mut [u16]) {
    let mut end = 0;
    for character in text.chars() {
        if end + character.len_utf16() >= buffer.len() {
            break;
        }
        end += character.encode_utf16(&mut buffer[end..]).len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_text_is_cut_between_characters_and_stays_closed() {
        let cut = |text: &str| {
            let mut buffer = [0; 4];
            copy_cut(text, &mut buffer);
            buffer
        };
        assert_eq!(cut("ab"), [0x61, 0x62, 0, 0]);
        assert_eq!(cut("abcd"), [0x61, 0x62, 0x63, 0]);
        assert_eq!(cut("a\u{1F600}"), [0x61, 0xD83D, 0xDE00, 0]);
        // Half of the pair would fit, so none of it goes in.
        assert_eq!(cut("ab\u{1F600}c"), [0x61, 0x62, 0, 0]);
    }

    #[test]
    fn no_window_is_an_error() {
        assert!(show(std::ptr::null_mut(), "VIRO", "Nothing is shown.").is_err());
    }
}
