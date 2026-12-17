//! What the catalog needs to know about this PC.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use viro_core::facts::{Facts, cpu_needs_parking};
use viro_core::resource::Hive;
use viro_core::state::Started;
use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_ADAPTERINFO, D3DKMT_CLOSEADAPTER, D3DKMT_ENUMADAPTERS2, D3DKMT_QUERYADAPTERINFO,
    D3DKMTCloseAdapter, D3DKMTEnumAdapters2, D3DKMTQueryAdapterInfo, KMTQAITYPE_WDDM_2_7_CAPS,
};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::GetProcessTimes;
use windows::Win32::UI::WindowsAndMessaging::{GetShellWindow, GetWindowThreadProcessId};

use crate::process::Process;
use crate::settings::{plans, registry};
use crate::version::windows_build;

pub fn facts() -> Facts {
    Facts {
        build: windows_build(),
        has_battery: has_battery(),
        gpu_scheduling: gpu_scheduling(),
        cpu_needs_parking: cpu_name().is_some_and(|name| cpu_needs_parking(&name)),
        home_edition: home_edition(),
        power_plans: plans().unwrap_or_default(),
    }
}

pub fn cpu_name() -> Option<String> {
    let key = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";
    registry::text(Hive::LocalMachine, key, "ProcessorNameString")
        .ok()?
        .map(|name| name.trim().to_owned())
}

/// The editions of Windows Home are all called Core in the registry.
fn home_edition() -> bool {
    let key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    registry::text(Hive::LocalMachine, key, "EditionID")
        .ok()
        .flatten()
        .is_some_and(|edition| edition.starts_with("Core"))
}

fn has_battery() -> bool {
    const NO_BATTERY: u8 = 128;
    const UNKNOWN: u8 = 255;
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: `status` receives the result.
    let read = unsafe { GetSystemPowerStatus(&mut status) }.is_ok();
    // When in doubt, treat the PC as a laptop, which offers fewer changes.
    !read || status.BatteryFlag == UNKNOWN || status.BatteryFlag & NO_BATTERY == 0
}

/// Whether any graphics driver supports hardware-accelerated scheduling.
fn gpu_scheduling() -> bool {
    let mut adapters = [D3DKMT_ADAPTERINFO::default(); 16];
    let mut list = D3DKMT_ENUMADAPTERS2 {
        NumAdapters: adapters.len() as u32,
        pAdapters: adapters.as_mut_ptr(),
    };
    // SAFETY: the array holds `NumAdapters` entries and outlives the call.
    if unsafe { D3DKMTEnumAdapters2(&mut list) }.is_err() {
        return false;
    }
    let mut supported = false;
    for adapter in adapters.iter().take(list.NumAdapters as usize) {
        let mut capabilities = 0u32;
        let mut query = D3DKMT_QUERYADAPTERINFO {
            hAdapter: adapter.hAdapter,
            Type: KMTQAITYPE_WDDM_2_7_CAPS,
            pPrivateDriverData: (&raw mut capabilities).cast(),
            PrivateDriverDataSize: size_of::<u32>() as u32,
        };
        // SAFETY: the handle came from the list, the buffer has the stated size,
        // and each handle is closed once.
        unsafe {
            if D3DKMTQueryAdapterInfo(&mut query).is_ok() {
                supported |= capabilities & 1 != 0;
            }
            let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
                hAdapter: adapter.hAdapter,
            });
        }
    }
    supported
}

pub fn started() -> Started {
    // SAFETY: takes no input.
    let uptime = Duration::from_millis(unsafe { GetTickCount64() });
    let windows = SystemTime::now()
        .checked_sub(uptime)
        .and_then(|start| start.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_millis() as u64);
    Started {
        windows,
        explorer: explorer().map_or(windows, |(_, started)| {
            let ticks = u64::from(started.dwHighDateTime) << 32 | u64::from(started.dwLowDateTime);
            filetime_to_unix_ms(ticks)
        }),
    }
}

/// The process that shows the desktop, and when it started.
pub(crate) fn explorer() -> Option<(u32, FILETIME)> {
    let mut id = 0;
    // SAFETY: neither call keeps a pointer.
    unsafe { GetWindowThreadProcessId(GetShellWindow(), Some(&mut id)) };
    let process = Process::open(id).ok()?;
    let mut times = [FILETIME::default(); 4];
    let [created, exited, kernel, user] = &mut times;
    // SAFETY: the process is open and the four outputs outlive the call.
    unsafe { GetProcessTimes(process.raw(), created, exited, kernel, user) }.ok()?;
    Some((id, *created))
}

/// Windows counts 100-nanosecond steps from 1601.
pub(crate) fn filetime_to_unix_ms(ticks: u64) -> u64 {
    const UNIX_EPOCH_MS: u64 = 11_644_473_600_000;
    (ticks / 10_000).saturating_sub(UNIX_EPOCH_MS)
}
