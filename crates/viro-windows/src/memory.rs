//! What the memory holds, and the Windows calls that empty parts of it.

use viro_core::error::{Result, ViroError};
use viro_core::memory::{AREAS, Area, Emptied, MemoryUse};
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

use crate::Context;

const READ: &str = "read how the memory is used";
const PAGE_BYTES: u64 = 4096;

/// Microsoft documents neither the number nor the structure. Both have been the
/// same since Windows Vista, and the test below compares them with the
/// documented counters.
const MEMORY_LISTS: SYSTEM_INFORMATION_CLASS = SYSTEM_INFORMATION_CLASS(80);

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
    Err(ViroError::Unsupported {
        reason: format!("VIRO cannot empty {} yet", area.info().title),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
