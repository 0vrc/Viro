#![cfg(windows)]

pub mod apps;
pub mod capture;
pub mod cleanup;
mod com;
pub mod console;
pub mod elevation;
pub mod facts;
pub mod hotkey;
pub mod jobs;
pub mod memory;
pub mod pipe;
pub mod probe;
pub mod process;
pub mod restore_point;
mod security;
pub mod settings;
pub mod shell;
pub mod startup;
pub mod storage;
pub mod title_bar;
pub mod toast;
pub mod tools;
pub mod usage;
pub mod version;

use viro_core::error::ViroError;
use windows::Win32::Foundation::{ERROR_SUCCESS, WIN32_ERROR};

/// Attaches what VIRO was doing to a Windows error.
pub(crate) trait Context<T> {
    fn context(self, action: &str) -> viro_core::error::Result<T>;
}

impl<T> Context<T> for windows::core::Result<T> {
    fn context(self, action: &str) -> viro_core::error::Result<T> {
        self.map_err(|error| ViroError::Windows {
            action: action.to_owned(),
            code: error.code().0,
            message: error.message(),
        })
    }
}

/// Power, network and registry functions return a plain error number.
pub(crate) fn check(error: WIN32_ERROR, action: &str) -> viro_core::error::Result<()> {
    if error == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(windows::core::Error::from(error.to_hresult())).context(action)
    }
}

/// Text in a fixed buffer, up to its first zero.
pub(crate) fn wide_text(buffer: &[u16]) -> String {
    let end = buffer
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end]).trim().to_owned()
}
