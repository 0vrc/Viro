//! A Windows notification from VIRO's icon in the tray.

use std::ffi::c_void;

use viro_core::error::{Result, ViroError};

/// `tray` is the handle of the window that owns the icon.
pub fn show(_tray: *mut c_void, _title: &str, _text: &str) -> Result<()> {
    Err(ViroError::Unsupported {
        reason: "VIRO has no notifications yet".into(),
    })
}
