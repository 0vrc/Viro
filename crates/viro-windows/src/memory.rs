//! What the memory holds, and the Windows calls that empty parts of it.

use std::ffi::c_void;

use viro_core::error::{Result, ViroError};
use viro_core::memory::{AREAS, Area, Emptied, MemoryUse};
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS};
use windows::Win32::Foundation::{
    ERROR_NOT_ALL_ASSIGNED, ERROR_NOT_READY, ERROR_UNRECOGNIZED_VOLUME, ERROR_WRITE_PROTECT,
    FVE_E_LOCKED_VOLUME, GENERIC_WRITE, GetLastError, HANDLE, NTSTATUS,
    STATUS_INVALID_DEVICE_REQUEST, STATUS_INVALID_INFO_CLASS, STATUS_INVALID_PARAMETER,
    STATUS_NOT_IMPLEMENTED, STATUS_NOT_SUPPORTED,
};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_DEBUG_NAME,
    SE_INCREASE_QUOTA_NAME, SE_PRIVILEGE_ENABLED, SE_PROF_SINGLE_PROCESS_NAME,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, FlushFileBuffers,
    GetDriveTypeW, GetLogicalDrives, OPEN_EXISTING,
};
use windows::Win32::System::Memory::SetSystemFileCacheSize;
use windows::Win32::System::ProcessStatus::{EmptyWorkingSet, EnumProcesses};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SET_QUOTA,
};
use windows::core::{HSTRING, Owned, PCWSTR};

use crate::Context;

const READ: &str = "read how the memory is used";
const PAGE_BYTES: u64 = 4096;

/// Microsoft documents neither the number nor the structure. Both have been the
/// same since Windows Vista, and the test below compares them with the
/// documented counters.
const MEMORY_LISTS: SYSTEM_INFORMATION_CLASS = SYSTEM_INFORMATION_CLASS(80);

// Microsoft does not document these numbers or the function that takes them.
const WRITE_MODIFIED_LIST: i32 = 3;
const PURGE_STANDBY_LIST: i32 = 4;
const PURGE_LOW_PRIORITY_STANDBY_LIST: i32 = 5;
const REGISTRY_RECONCILIATION: SYSTEM_INFORMATION_CLASS = SYSTEM_INFORMATION_CLASS(155);

windows::core::link!("ntdll.dll" "system" fn NtSetSystemInformation(
    class: SYSTEM_INFORMATION_CLASS,
    information: *const c_void,
    length: u32
) -> NTSTATUS);

/// Every field is a number of pages.
#[repr(C)]
#[derive(Default)]
struct MemoryLists {
    zeroed: u64,
    free: u64,
    modified: u64,
    modified_without_write: u64,
    bad: u64,
    standby_by_priority: [u64; 8],
    reused_by_priority: [u64; 8],
    modified_for_page_file: u64,
}

pub fn read() -> Result<MemoryUse> {
    let status = status()?;
    let lists = lists()?;
    Ok(MemoryUse {
        total: status.ullTotalPhys,
        available: status.ullAvailPhys,
        standby: lists.standby_by_priority.iter().sum::<u64>() * PAGE_BYTES,
        modified: (lists.modified + lists.modified_without_write) * PAGE_BYTES,
    })
}

pub(crate) fn status() -> Result<MEMORYSTATUSEX> {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: the structure is valid for writes and its size is set.
    unsafe { GlobalMemoryStatusEx(&mut status) }.context(READ)?;
    Ok(status)
}

fn lists() -> Result<MemoryLists> {
    let mut lists = MemoryLists::default();
    // SAFETY: the structure is valid for writes of the given size.
    unsafe {
        NtQuerySystemInformation(
            MEMORY_LISTS,
            (&raw mut lists).cast(),
            size_of::<MemoryLists>() as u32,
            &mut 0,
        )
    }
    .ok()
    .context(READ)?;
    Ok(lists)
}

/// Empties the areas in the order of `AREAS`, each at most once. One that fails
/// does not stop the others.
pub fn empty(areas: &[Area]) -> Vec<Emptied> {
    AREAS
        .iter()
        .map(|info| info.area)
        .filter(|area| areas.contains(area))
        .map(|area| Emptied {
            area,
            problem: empty_one(area).err(),
        })
        .collect()
}

fn empty_one(area: Area) -> Result<()> {
    match area {
        Area::WorkingSets => working_sets(),
        Area::SystemFileCache => system_file_cache(),
        Area::ModifiedFileCache => modified_file_cache(),
        Area::ModifiedPageList => memory_lists(WRITE_MODIFIED_LIST),
        Area::StandbyList => memory_lists(PURGE_STANDBY_LIST),
        Area::LowPriorityStandbyList => memory_lists(PURGE_LOW_PRIORITY_STANDBY_LIST),
        Area::RegistryCache => registry_cache(),
    }
}

fn registry_cache() -> Result<()> {
    // SAFETY: this class takes no data.
    outcome(unsafe { NtSetSystemInformation(REGISTRY_RECONCILIATION, std::ptr::null(), 0) })
}

/// Switches on a privilege that the token of this process holds.
fn enable(privilege: PCWSTR) -> Result<()> {
    const ACTION: &str = "get the right to clean memory";
    let mut token = HANDLE::default();
    let mut state = TOKEN_PRIVILEGES {
        PrivilegeCount: 1,
        Privileges: [LUID_AND_ATTRIBUTES {
            Attributes: SE_PRIVILEGE_ENABLED,
            ..Default::default()
        }],
    };
    // SAFETY: every pointer is valid for the call, and the new handle is closed
    // on return.
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token)
            .context(ACTION)?;
        let token = Owned::new(token);
        LookupPrivilegeValueW(None, privilege, &mut state.Privileges[0].Luid).context(ACTION)?;
        AdjustTokenPrivileges(*token, false, Some(&state), 0, None, None).context(ACTION)?;
        // It succeeds even when the token does not hold the privilege.
        if GetLastError() == ERROR_NOT_ALL_ASSIGNED {
            return crate::check(ERROR_NOT_ALL_ASSIGNED, ACTION);
        }
    }
    Ok(())
}

fn working_sets() -> Result<()> {
    // Only reaches more processes, so it is fine to go on without it.
    let _ = enable(SE_DEBUG_NAME);
    let mut ids = vec![0u32; 1024];
    loop {
        let size = size_of_val(ids.as_slice()) as u32;
        let mut written = 0;
        // SAFETY: `ids` is valid for writes of `size` bytes.
        unsafe { EnumProcesses(ids.as_mut_ptr(), size, &mut written) }
            .context("list the running programs")?;
        // A full list may have left some out.
        if written < size {
            ids.truncate(written as usize / size_of::<u32>());
            break;
        }
        ids.resize(ids.len() * 2, 0);
    }
    // Stays an error until one process was emptied.
    let mut emptied = Err(windows::core::Error::empty());
    for id in ids {
        // SAFETY: takes no pointers, and the new handle is closed right after.
        let one = unsafe {
            OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                false,
                id,
            )
            .and_then(|process| EmptyWorkingSet(*Owned::new(process)))
        };
        if emptied.is_err() {
            emptied = one;
        }
    }
    emptied.context("empty the working sets")
}

fn system_file_cache() -> Result<()> {
    enable(SE_INCREASE_QUOTA_NAME)?;
    // SAFETY: takes no pointers. Both sizes at their maximum mean "empty it".
    unsafe { SetSystemFileCacheSize(usize::MAX, usize::MAX, 0) }
        .context("empty the system file cache")
}

/// Every drive is tried. The first failure is reported.
fn modified_file_cache() -> Result<()> {
    const FIXED: u32 = 3;
    // SAFETY: takes no input.
    let present = unsafe { GetLogicalDrives() };
    let mut first = Ok(());
    for (index, letter) in ('A'..='Z').enumerate() {
        let root = HSTRING::from(format!(r"{letter}:\"));
        // SAFETY: Windows only reads the path, which outlives the call.
        if present & (1 << index) == 0 || unsafe { GetDriveTypeW(&root) } != FIXED {
            continue;
        }
        let flushed = flush(letter);
        if first.is_ok() {
            first = flushed;
        }
    }
    first
}

fn flush(letter: char) -> Result<()> {
    let path = HSTRING::from(format!(r"\\.\{letter}:"));
    // SAFETY: the path outlives the call, and the handle is closed on return.
    let flushed = unsafe {
        CreateFileW(
            &path,
            GENERIC_WRITE.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
        .and_then(|volume| FlushFileBuffers(*Owned::new(volume)))
    };
    match flushed {
        // No file system, not ready, locked or read only: nothing waits there.
        Err(error)
            if [
                ERROR_NOT_READY.to_hresult(),
                ERROR_UNRECOGNIZED_VOLUME.to_hresult(),
                ERROR_WRITE_PROTECT.to_hresult(),
                FVE_E_LOCKED_VOLUME,
            ]
            .contains(&error.code()) =>
        {
            Ok(())
        }
        flushed => flushed.context(&format!("write the waiting changes to drive {letter}:")),
    }
}

fn memory_lists(command: i32) -> Result<()> {
    enable(SE_PROF_SINGLE_PROCESS_NAME)?;
    // SAFETY: the pointer and size describe `command`, which outlives the call.
    outcome(unsafe {
        NtSetSystemInformation(
            MEMORY_LISTS,
            (&raw const command).cast(),
            size_of::<i32>() as u32,
        )
    })
}

/// A Windows without the call is told apart, so that VIRO can stop offering it.
fn outcome(status: NTSTATUS) -> Result<()> {
    if [
        STATUS_INVALID_INFO_CLASS,
        STATUS_NOT_IMPLEMENTED,
        STATUS_NOT_SUPPORTED,
        STATUS_INVALID_PARAMETER,
        STATUS_INVALID_DEVICE_REQUEST,
    ]
    .contains(&status)
    {
        return Err(ViroError::Unsupported {
            reason: "This version of Windows cannot empty this part of memory".into(),
        });
    }
    status.ok().context("empty a part of memory")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_call_that_windows_does_not_know_counts_as_unsupported() {
        use windows::Win32::Foundation::{STATUS_PRIVILEGE_NOT_HELD, STATUS_SUCCESS};
        assert_eq!(outcome(STATUS_SUCCESS), Ok(()));
        assert!(matches!(
            outcome(STATUS_INVALID_INFO_CLASS),
            Err(ViroError::Unsupported { .. })
        ));
        assert!(matches!(
            outcome(STATUS_PRIVILEGE_NOT_HELD),
            Err(ViroError::Windows { .. })
        ));
    }

    /// The documented counters of Windows, which are slower to read.
    #[test]
    fn the_lists_agree_with_the_counters_of_windows() {
        #[derive(serde::Deserialize)]
        #[serde(rename = "Win32_PerfRawData_PerfOS_Memory")]
        #[serde(rename_all = "PascalCase")]
        struct Counters {
            modified_page_list_bytes: u64,
            standby_cache_core_bytes: u64,
            standby_cache_normal_priority_bytes: u64,
            standby_cache_reserve_bytes: u64,
        }
        let counters: Vec<Counters> = wmi::WMIConnection::new().unwrap().query().unwrap();
        let counters = &counters[0];
        let memory = read().unwrap();
        // Both change all the time, so they are only close to each other.
        let near = |left: u64, right: u64| left.abs_diff(right) < memory.total / 20;
        let standby = counters.standby_cache_core_bytes
            + counters.standby_cache_normal_priority_bytes
            + counters.standby_cache_reserve_bytes;
        assert!(
            near(memory.standby, standby),
            "standby {} is not {standby}",
            memory.standby
        );
        assert!(
            near(memory.modified, counters.modified_page_list_bytes),
            "modified {} is not {}",
            memory.modified,
            counters.modified_page_list_bytes
        );
        assert!(memory.available >= memory.standby && memory.available < memory.total);
    }
}
