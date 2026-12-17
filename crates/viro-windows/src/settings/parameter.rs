use std::ffi::c_void;

use viro_core::error::{Result, ViroError};
use viro_core::resource::{Parameter, Value};
use windows::Win32::UI::Accessibility::{FILTERKEYS, STICKYKEYS, STICKYKEYS_FLAGS, TOGGLEKEYS};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SPI_GETFILTERKEYS, SPI_GETKEYBOARDDELAY, SPI_GETMENUSHOWDELAY,
    SPI_GETMOUSE, SPI_GETSTICKYKEYS, SPI_GETTOGGLEKEYS, SPI_SETCLIENTAREAANIMATION,
    SPI_SETFILTERKEYS, SPI_SETKEYBOARDDELAY, SPI_SETMENUSHOWDELAY, SPI_SETMOUSE, SPI_SETSTICKYKEYS,
    SPI_SETTOGGLEKEYS, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SYSTEM_PARAMETERS_INFO_ACTION,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

use crate::Context;

/// The same bit in all three accessibility structures.
const SHORTCUT: u32 = 0x4;

pub fn read(parameter: Parameter) -> Result<Value> {
    Ok(match parameter {
        Parameter::PointerAcceleration => {
            let mut mouse = [0i32; 3];
            get(SPI_GETMOUSE, 0, &mut mouse)?;
            Value::Text(format!("{} {} {}", mouse[0], mouse[1], mouse[2]).into())
        }
        Parameter::StickyKeysShortcut => Value::Flag(sticky()?.dwFlags.0 & SHORTCUT != 0),
        Parameter::FilterKeysShortcut => Value::Flag(filter()?.dwFlags & SHORTCUT != 0),
        Parameter::ToggleKeysShortcut => Value::Flag(toggle()?.dwFlags & SHORTCUT != 0),
        Parameter::KeyboardDelay => {
            let mut delay = 0i32;
            get(SPI_GETKEYBOARDDELAY, 0, &mut delay)?;
            Value::Number(delay as u32)
        }
        Parameter::MenuDelay => {
            let mut delay = 0u32;
            get(SPI_GETMENUSHOWDELAY, 0, &mut delay)?;
            Value::Number(delay)
        }
        Parameter::Animations => {
            let mut on = 0i32;
            get(SPI_GETCLIENTAREAANIMATION, 0, &mut on)?;
            Value::Flag(on != 0)
        }
    })
}

pub fn write(parameter: Parameter, value: &Value) -> Result<()> {
    match (parameter, value) {
        (Parameter::PointerAcceleration, Value::Text(text)) => {
            let numbers: Vec<i32> = text
                .split(' ')
                .filter_map(|part| part.parse().ok())
                .collect();
            let mut mouse: [i32; 3] = numbers.try_into().map_err(|_| refused(value))?;
            set(SPI_SETMOUSE, 0, (&raw mut mouse).cast())
        }
        (Parameter::StickyKeysShortcut, Value::Flag(on)) => {
            let mut keys = sticky()?;
            keys.dwFlags = STICKYKEYS_FLAGS(with_shortcut(keys.dwFlags.0, *on));
            set(SPI_SETSTICKYKEYS, keys.cbSize, (&raw mut keys).cast())
        }
        (Parameter::FilterKeysShortcut, Value::Flag(on)) => {
            let mut keys = filter()?;
            keys.dwFlags = with_shortcut(keys.dwFlags, *on);
            set(SPI_SETFILTERKEYS, keys.cbSize, (&raw mut keys).cast())
        }
        (Parameter::ToggleKeysShortcut, Value::Flag(on)) => {
            let mut keys = toggle()?;
            keys.dwFlags = with_shortcut(keys.dwFlags, *on);
            set(SPI_SETTOGGLEKEYS, keys.cbSize, (&raw mut keys).cast())
        }
        (Parameter::KeyboardDelay, Value::Number(delay)) => {
            set(SPI_SETKEYBOARDDELAY, *delay, std::ptr::null_mut())
        }
        (Parameter::MenuDelay, Value::Number(delay)) => {
            set(SPI_SETMENUSHOWDELAY, *delay, std::ptr::null_mut())
        }
        // Windows takes this switch as the pointer itself, not behind one.
        (Parameter::Animations, Value::Flag(on)) => set(
            SPI_SETCLIENTAREAANIMATION,
            0,
            std::ptr::without_provenance_mut(usize::from(*on)),
        ),
        _ => Err(refused(value)),
    }
}

fn with_shortcut(flags: u32, on: bool) -> u32 {
    if on {
        flags | SHORTCUT
    } else {
        flags & !SHORTCUT
    }
}

fn sticky() -> Result<STICKYKEYS> {
    let mut keys = STICKYKEYS {
        cbSize: size_of::<STICKYKEYS>() as u32,
        ..Default::default()
    };
    get(SPI_GETSTICKYKEYS, keys.cbSize, &mut keys)?;
    Ok(keys)
}

fn filter() -> Result<FILTERKEYS> {
    let mut keys = FILTERKEYS {
        cbSize: size_of::<FILTERKEYS>() as u32,
        ..Default::default()
    };
    get(SPI_GETFILTERKEYS, keys.cbSize, &mut keys)?;
    Ok(keys)
}

fn toggle() -> Result<TOGGLEKEYS> {
    let mut keys = TOGGLEKEYS {
        cbSize: size_of::<TOGGLEKEYS>() as u32,
        ..Default::default()
    };
    get(SPI_GETTOGGLEKEYS, keys.cbSize, &mut keys)?;
    Ok(keys)
}

fn get<T>(action: SYSTEM_PARAMETERS_INFO_ACTION, number: u32, output: &mut T) -> Result<()> {
    // SAFETY: each caller passes the type that `action` is documented to fill.
    unsafe {
        SystemParametersInfoW(
            action,
            number,
            Some((&raw mut *output).cast::<c_void>()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS::default(),
        )
    }
    .context("read an input setting")
}

fn set(action: SYSTEM_PARAMETERS_INFO_ACTION, number: u32, input: *mut c_void) -> Result<()> {
    // SAFETY: each caller passes the pointer that `action` is documented to read.
    unsafe {
        SystemParametersInfoW(
            action,
            number,
            Some(input),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .context("change an input setting")
}

fn refused(value: &Value) -> ViroError {
    ViroError::Unsupported {
        reason: format!("This setting cannot hold \"{value}\""),
    }
}
