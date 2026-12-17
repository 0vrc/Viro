use std::ffi::c_void;

use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWINDOWATTRIBUTE,
    DwmSetWindowAttribute,
};

use crate::{Context, version::windows_build};

const FIRST_BUILD_WITH_CAPTION_COLORS: u32 = 22000;

/// Paints the native title bar to match VIRO's canvas. Windows 10 has no such
/// setting and keeps the system dark title bar.
pub fn paint_black(window: HWND) -> viro_core::error::Result<()> {
    if windows_build() < FIRST_BUILD_WITH_CAPTION_COLORS {
        return Ok(());
    }
    set_color(window, DWMWA_CAPTION_COLOR, COLORREF(0x0000_0000))?;
    set_color(window, DWMWA_TEXT_COLOR, COLORREF(0x008C_8C8C))?;
    set_color(window, DWMWA_BORDER_COLOR, COLORREF(0x0024_2424))
}

fn set_color(
    window: HWND,
    attribute: DWMWINDOWATTRIBUTE,
    color: COLORREF,
) -> viro_core::error::Result<()> {
    // SAFETY: the pointer and size describe `color`, which outlives the call.
    unsafe {
        DwmSetWindowAttribute(
            window,
            attribute,
            (&raw const color).cast::<c_void>(),
            size_of::<COLORREF>() as u32,
        )
    }
    .context("colour the title bar")
}
