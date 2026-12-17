use viro_core::error::{Result, ViroError};
use viro_core::report::{
    Memory, Network, NetworkKind, Power, Probe, Processor, Security, WindowsInfo,
};
use viro_core::resource::{Hive, Reading, Value};
use windows::Wdk::System::SystemInformation::{
    NtQuerySystemInformation, SystemCodeIntegrityInformation,
};
use windows::Win32::NetworkManagement::IpHelper::{
    ConvertInterfaceGuidToLuid, GetIfEntry2, IF_TYPE_ETHERNET_CSMACD, IF_TYPE_IEEE80211,
    MIB_IF_ROW2,
};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{
    GetLogicalProcessorInformationEx, GlobalMemoryStatusEx, MEMORYSTATUSEX, RelationProcessorCore,
};
use windows::Win32::System::WindowsProgramming::{
    CODEINTEGRITY_OPTION_HVCI_KMCI_ENABLED, SYSTEM_CODEINTEGRITY_INFORMATION,
};
use windows::core::GUID;

use super::firmware;
use crate::facts::cpu_name;
use crate::settings::{network as settings, registry};
use crate::version::windows_build;
use crate::{Context, check, wide_text};

const MACHINE: Hive = Hive::LocalMachine;

pub fn windows(started: u64) -> WindowsInfo {
    const KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let text = |name| registry::text(MACHINE, KEY, name).ok().flatten();
    let build = windows_build();
    let mut name = text("ProductName").unwrap_or_else(|| "Windows".into());
    // Microsoft never updated this text for Windows 11.
    if build >= 22000 {
        name = name.replacen("Windows 10", "Windows 11", 1);
    }
    if let Some(version) = text("DisplayVersion") {
        name = format!("{name} {version}");
    }
    let build = match registry::read(MACHINE, KEY, "UBR") {
        Ok(Reading::Value(Value::Number(revision))) => format!("{build}.{revision}"),
        _ => build.to_string(),
    };
    WindowsInfo {
        name,
        build,
        started,
    }
}

pub fn processor() -> Result<Processor> {
    let name = cpu_name().ok_or_else(|| ViroError::Unsupported {
        reason: "Windows does not name the processor".into(),
    })?;
    let mut size = 0;
    // SAFETY: the first call only asks for the size. The second receives a buffer
    // of that size, in whole words because Windows writes aligned structures.
    let buffer = unsafe {
        let _ = GetLogicalProcessorInformationEx(RelationProcessorCore, None, &mut size);
        let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
        GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            Some(buffer.as_mut_ptr().cast()),
            &mut size,
        )
        .context("count the processor cores")?;
        buffer
    };
    let bytes: Vec<u8> = buffer
        .iter()
        .flat_map(|word| word.to_ne_bytes())
        .take(size as usize)
        .collect();
    let cores = cores(&bytes);
    let fastest = cores.iter().map(|core| core.class).max().unwrap_or(0);
    Ok(Processor {
        name,
        cores: cores.len() as u32,
        efficiency_cores: cores.iter().filter(|core| core.class < fastest).count() as u32,
        threads: cores.iter().map(|core| core.threads).sum(),
    })
}

struct Core {
    /// Higher is faster.
    class: u8,
    threads: u32,
}

/// Reads SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX records, which state their own
/// length.
fn cores(mut records: &[u8]) -> Vec<Core> {
    const EFFICIENCY_CLASS: usize = 9;
    const GROUPS: usize = 30;
    const MASKS: usize = 32;
    const MASK_STRIDE: usize = 16;
    let mut cores = Vec::new();
    while let [_, _, _, _, a, b, c, d, ..] = *records {
        let size = u32::from_le_bytes([a, b, c, d]) as usize;
        if size < MASKS || size > records.len() {
            break;
        }
        let (record, rest) = records.split_at(size);
        let groups = usize::from(u16::from_le_bytes([record[GROUPS], record[GROUPS + 1]]));
        let threads = record[MASKS..]
            .chunks(MASK_STRIDE)
            .take(groups)
            .flat_map(|group| group.iter().take(8))
            .map(|byte| byte.count_ones())
            .sum();
        cores.push(Core {
            class: record[EFFICIENCY_CLASS],
            threads,
        });
        records = rest;
    }
    cores
}

pub fn memory(tables: &[u8]) -> Result<Memory> {
    let (modules, slots) = firmware::modules(tables);
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: the structure states its own size and outlives the call.
    unsafe { GlobalMemoryStatusEx(&mut status) }.context("read the amount of memory")?;
    Ok(Memory {
        usable_bytes: status.ullTotalPhys,
        modules,
        slots,
    })
}

pub fn network() -> Result<Network> {
    let id = settings::active()?;
    let mut row = MIB_IF_ROW2::default();
    // SAFETY: both structures outlive the calls.
    unsafe {
        check(
            ConvertInterfaceGuidToLuid(&GUID::from_u128(id), &mut row.InterfaceLuid),
            "identify the network connection",
        )?;
        check(GetIfEntry2(&mut row), "read the network connection")?;
    }
    let kind = match row.Type {
        IF_TYPE_ETHERNET_CSMACD => NetworkKind::Wired,
        IF_TYPE_IEEE80211 => NetworkKind::Wireless,
        _ => NetworkKind::Other,
    };
    Ok(Network {
        name: wide_text(&row.Alias),
        adapter: wide_text(&row.Description),
        kind,
        // Windows uses the highest number for "not known".
        bits_per_second: match row.ReceiveLinkSpeed {
            u64::MAX => 0,
            speed => speed,
        },
        supports_gigabit: kind == NetworkKind::Wired && supports_gigabit(id).unwrap_or(false),
    })
}

/// Microsoft fixes the numbers of the link speeds a driver can offer. Five and
/// six are one gigabit, and everything above is faster.
fn supports_gigabit(id: u128) -> Result<bool> {
    let key = settings::adapter_key(id)?;
    let speeds = registry::open(MACHINE, &format!(r"{key}\Ndi\Params\*SpeedDuplex\enum"))?;
    let Some(speeds) = speeds else {
        return Ok(false);
    };
    let offered = speeds.values().context("read the network speeds")?;
    Ok(offered
        .filter_map(|(number, _)| number.parse::<u32>().ok())
        .any(|number| number >= 5))
}

pub fn power() -> Result<Power> {
    const NO_BATTERY: u8 = 128;
    const UNKNOWN: u8 = 255;
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: `status` receives the result.
    unsafe { GetSystemPowerStatus(&mut status) }.context("read the power source")?;
    let has_battery = status.BatteryFlag != UNKNOWN && status.BatteryFlag & NO_BATTERY == 0;
    Ok(Power {
        plugged_in: status.ACLineStatus != 0,
        battery_percent: (has_battery && status.BatteryLifePercent != UNKNOWN)
            .then_some(status.BatteryLifePercent),
    })
}

pub fn security() -> Security {
    let key = r"SYSTEM\CurrentControlSet\Control\SecureBoot\State";
    let secure_boot = match registry::read(MACHINE, key, "UEFISecureBootEnabled") {
        Ok(Reading::Value(Value::Number(on))) => Probe::Known(on == 1),
        Ok(_) => Probe::Unknown("This PC starts without UEFI".into()),
        Err(error) => Probe::Unknown(error.to_string()),
    };
    Security {
        memory_integrity: memory_integrity().into(),
        secure_boot,
    }
}

fn memory_integrity() -> Result<bool> {
    let mut information = SYSTEM_CODEINTEGRITY_INFORMATION {
        Length: size_of::<SYSTEM_CODEINTEGRITY_INFORMATION>() as u32,
        ..Default::default()
    };
    // SAFETY: the structure states its own size and outlives the call.
    unsafe {
        NtQuerySystemInformation(
            SystemCodeIntegrityInformation,
            (&raw mut information).cast(),
            information.Length,
            std::ptr::null_mut(),
        )
    }
    .ok()
    .context("read the state of Memory Integrity")?;
    Ok(information.CodeIntegrityOptions & CODEINTEGRITY_OPTION_HVCI_KMCI_ENABLED != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(class: u8, mask: u64) -> Vec<u8> {
        let mut record = vec![0; 48];
        record[4] = 48;
        record[9] = class;
        record[30] = 1;
        record[32..40].copy_from_slice(&mask.to_le_bytes());
        record
    }

    #[test]
    fn hybrid_cores_and_threads_are_counted() {
        let records = [record(1, 0b11), record(1, 0b1100), record(0, 0b1_0000)].concat();
        let cores = cores(&records);
        assert_eq!(cores.len(), 3);
        assert_eq!(cores.iter().map(|core| core.threads).sum::<u32>(), 5);
        assert_eq!(cores.iter().filter(|core| core.class == 0).count(), 1);
    }

    #[test]
    fn a_damaged_record_ends_the_list() {
        let mut broken = record(0, 1);
        broken[4] = 200;
        assert!(cores(&broken).is_empty());
    }
}
