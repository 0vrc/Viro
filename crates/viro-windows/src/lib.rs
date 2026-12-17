#![cfg(windows)]

pub mod console;
pub mod elevation;
pub mod pipe;
pub mod process;
pub mod title_bar;
pub mod version;

use viro_core::error::ViroError;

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
