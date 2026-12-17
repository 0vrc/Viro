use viro_core::error::Result;
use viro_core::report::{Display, Graphics};
use windows::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
    DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_MODE_INFO,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED,
    DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME,
    DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QDC_ONLY_ACTIVE_PATHS,
    QueryDisplayConfig,
};
use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIAdapter1, IDXGIDevice, IDXGIFactory1,
};
use windows::Win32::Graphics::Gdi::{
    DEVMODEW, ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_FLAGS, ENUM_DISPLAY_SETTINGS_MODE,
    EnumDisplaySettingsExW,
};
use windows::core::{Interface, PCWSTR};

use crate::{Context, check, wide_text};

pub fn graphics() -> Result<Vec<Graphics>> {
    // SAFETY: plain COM calls on objects that this function holds.
    let factory: IDXGIFactory1 =
        unsafe { CreateDXGIFactory1() }.context("list the graphics cards")?;
    let mut cards = Vec::new();
    for index in 0.. {
        // SAFETY: as above. The list ends with an error.
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(index) }) else {
            break;
        };
        cards.extend(card(&adapter)?);
    }
    Ok(cards)
}

/// `None` for the software renderer that Windows adds to the list.
fn card(adapter: &IDXGIAdapter1) -> Result<Option<Graphics>> {
    // SAFETY: the adapter is alive.
    let description = unsafe { adapter.GetDesc1() }.context("read a graphics card")?;
    if description.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
        return Ok(None);
    }
    // SAFETY: the adapter is alive and the interface id is a constant.
    let version = unsafe { adapter.CheckInterfaceSupport(&IDXGIDevice::IID) }.ok();
    Ok(Some(Graphics {
        id: luid(description.AdapterLuid),
        name: wide_text(&description.Description),
        dedicated_bytes: description.DedicatedVideoMemory as u64,
        driver: version.map(|version| {
            let part = |shift: i64| (version >> shift) & 0xFFFF;
            format!("{}.{}.{}.{}", part(48), part(32), part(16), part(0))
        }),
    }))
}

fn luid(luid: LUID) -> i64 {
    i64::from(luid.HighPart) << 32 | i64::from(luid.LowPart)
}

pub fn displays() -> Result<Vec<Display>> {
    const ACTION: &str = "list the displays";
    let (mut path_count, mut mode_count) = (0, 0);
    // SAFETY: both counts receive results.
    let error = unsafe {
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count)
    };
    check(error, ACTION)?;
    let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
    let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
    // SAFETY: both arrays have the sizes that are passed with them.
    let error = unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            None,
        )
    };
    check(error, ACTION)?;
    paths.truncate(path_count as usize);
    Ok(paths.iter().filter_map(display).collect())
}

fn display(path: &DISPLAYCONFIG_PATH_INFO) -> Option<Display> {
    let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
            size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
            adapterId: path.sourceInfo.adapterId,
            id: path.sourceInfo.id,
        },
        ..Default::default()
    };
    let mut target = DISPLAYCONFIG_TARGET_DEVICE_NAME {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
            size: size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32,
            adapterId: path.targetInfo.adapterId,
            id: path.targetInfo.id,
        },
        ..Default::default()
    };
    // SAFETY: each structure starts with a header that states its type and size,
    // and the pointers cover the whole structure.
    unsafe {
        if DisplayConfigGetDeviceInfo((&raw mut source).cast()) != 0 {
            return None;
        }
        let _ = DisplayConfigGetDeviceInfo((&raw mut target).cast());
    }
    let device = PCWSTR(source.viewGdiDeviceName.as_ptr());
    let now = mode(device, ENUM_CURRENT_SETTINGS)?;
    let highest = (0..)
        .map_while(|index| mode(device, ENUM_DISPLAY_SETTINGS_MODE(index)))
        .filter(|mode| (mode.width, mode.height) == (now.width, now.height))
        .map(|mode| mode.refresh)
        .max()
        .unwrap_or(now.refresh);
    let built_in = [
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED,
    ]
    .contains(&path.targetInfo.outputTechnology);
    let name = match wide_text(&target.monitorFriendlyDeviceName) {
        _ if built_in => "Built-in display".to_owned(),
        name if name.is_empty() => "Display".to_owned(),
        name => name,
    };
    Some(Display {
        name,
        built_in,
        width: now.width,
        height: now.height,
        refresh: now.refresh,
        highest_refresh: highest.max(now.refresh),
        graphics: luid(path.sourceInfo.adapterId),
    })
}

struct Mode {
    width: u32,
    height: u32,
    refresh: u32,
}

fn mode(device: PCWSTR, which: ENUM_DISPLAY_SETTINGS_MODE) -> Option<Mode> {
    let mut mode = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    // SAFETY: the name is a terminated text that the caller holds, and the
    // structure states its own size.
    let found =
        unsafe { EnumDisplaySettingsExW(device, which, &mut mode, ENUM_DISPLAY_SETTINGS_FLAGS(0)) };
    found.as_bool().then_some(Mode {
        width: mode.dmPelsWidth,
        height: mode.dmPelsHeight,
        refresh: mode.dmDisplayFrequency,
    })
}
