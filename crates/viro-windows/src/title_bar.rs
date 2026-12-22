use std::ffi::c_void;

use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CAPTION_COLOR, DWMWA_COLOR_DEFAULT, DwmSetWindowAttribute,
};

use crate::{Context, version::windows_build};

const FIRST_BUILD_WITH_CAPTION_COLORS: u32 = 22000;

/// Paints the native title bar in one colour. `None` hands it back to Windows,
/// which glass needs. Windows 10 has no such setting and keeps its own colour.
pub fn paint(window: HWND, colour: Option<[u8; 3]>) -> viro_core::error::Result<()> {
    if windows_build() < FIRST_BUILD_WITH_CAPTION_COLORS {
        return Ok(());
    }
    let colour = COLORREF(colour.map_or(DWMWA_COLOR_DEFAULT, |[red, green, blue]| {
        u32::from_le_bytes([red, green, blue, 0])
    }));
    // SAFETY: the pointer and size describe `colour`, which outlives the call.
    unsafe {
        DwmSetWindowAttribute(
            window,
            DWMWA_CAPTION_COLOR,
            (&raw const colour).cast::<c_void>(),
            size_of::<COLORREF>() as u32,
        )
    }
    .context("colour the title bar")
}
