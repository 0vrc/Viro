//! Reads every process in one call. Opening them one by one would miss the
//! protected ones, and count them as using nothing.

use std::mem::size_of;

use viro_core::error::Result;
use viro_core::usage::{Process, Snapshot};
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};
use windows::Win32::Foundation::{FILETIME, STATUS_INFO_LENGTH_MISMATCH};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::System::WindowsProgramming::SYSTEM_PROCESS_INFORMATION;

use crate::Context;

const READ: &str = "read the running programs";

pub fn snapshot() -> Result<Snapshot> {
    let (mut idle, mut kernel, mut user) = Default::default();
    // SAFETY: the three times are valid for writes.
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.context(READ)?;
    let mut memory = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: the structure is valid for writes and its size is set.
    unsafe { GlobalMemoryStatusEx(&mut memory) }.context(READ)?;
    Ok(Snapshot {
        processes: processes(&process_list()?),
        // Windows counts idle time as part of the kernel time.
        time: ticks(kernel) + ticks(user),
        idle: ticks(idle),
        memory_used: memory.ullTotalPhys - memory.ullAvailPhys,
        memory_total: memory.ullTotalPhys,
    })
}

fn ticks(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

/// The list as Windows wrote it. `u64` gives the alignment its entries need.
fn process_list() -> Result<Vec<u64>> {
    let mut list = vec![0u64; 64 * 1024];
    loop {
        let bytes = (list.len() * size_of::<u64>()) as u32;
        let mut needed = 0;
        // SAFETY: the list is valid for writes of the given size.
        let status = unsafe {
            NtQuerySystemInformation(
                SystemProcessInformation,
                list.as_mut_ptr().cast(),
                bytes,
                &mut needed,
            )
        };
        if status == STATUS_INFO_LENGTH_MISMATCH && list.len() < 8 * 1024 * 1024 {
            // Programs start between two calls, so leave some room.
            list = vec![0; list.len().max(needed as usize / size_of::<u64>()) * 2];
            continue;
        }
        status.ok().context(READ)?;
        return Ok(list);
    }
}

fn processes(list: &[u64]) -> Vec<Process> {
    // Windows documents the name and the id. The places of the rest inside
    // `Reserved1` have been the same since Windows Vista, and the test below
    // compares them with the documented calls.
    const PRIVATE_MEMORY: usize = 0;
    const STARTED: usize = 3;
    const USER_TIME: usize = 4;
    const KERNEL_TIME: usize = 5;

    let mut processes = Vec::new();
    let mut at = 0;
    while at + size_of::<SYSTEM_PROCESS_INFORMATION>() <= size_of_val(list) {
        // SAFETY: the entry lies inside the list, and its fields are numbers
        // and pointers, for which every value is valid.
        let entry = unsafe {
            list.as_ptr()
                .byte_add(at)
                .cast::<SYSTEM_PROCESS_INFORMATION>()
                .read_unaligned()
        };
        let (fields, _) = entry.Reserved1.as_chunks::<8>();
        let field = |index: usize| u64::from_le_bytes(fields[index]);
        let name = entry.ImageName;
        let name = if name.Buffer.is_null() {
            "System".to_owned()
        } else {
            // SAFETY: Windows wrote the name into the list, which is alive.
            let letters =
                unsafe { std::slice::from_raw_parts(name.Buffer.0, usize::from(name.Length) / 2) };
            String::from_utf16_lossy(letters)
        };
        let id = entry.UniqueProcessId.0 as usize as u32;
        // Process zero stands for the time when nothing runs.
        if id != 0 {
            processes.push(Process {
                id,
                started: field(STARTED),
                name,
                busy: field(USER_TIME) + field(KERNEL_TIME),
                memory: field(PRIVATE_MEMORY),
            });
        }
        if entry.NextEntryOffset == 0 {
            break;
        }
        at += entry.NextEntryOffset as usize;
    }
    processes
}

#[cfg(test)]
mod tests {
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    use super::*;

    #[test]
    fn the_list_agrees_with_the_documented_calls() {
        let now = snapshot().unwrap();
        let own = std::process::id();
        let own = now.processes.iter().find(|one| one.id == own).unwrap();
        let file = std::env::current_exe().unwrap();
        assert_eq!(own.name, file.file_name().unwrap().to_string_lossy());

        let (mut started, mut ended, mut kernel, mut user) = Default::default();
        // SAFETY: the process is this one, and the times are valid for writes.
        unsafe {
            GetProcessTimes(
                GetCurrentProcess(),
                &mut started,
                &mut ended,
                &mut kernel,
                &mut user,
            )
        }
        .unwrap();
        assert_eq!(own.started, ticks(started));
        assert!(own.busy <= ticks(kernel) + ticks(user));
        assert!((100 << 10..1 << 30).contains(&own.memory));
        assert!(now.idle < now.time && now.memory_used < now.memory_total);
    }

    #[test]
    fn protected_processes_are_counted_too() {
        let now = snapshot().unwrap();
        // Windows can trim an idle service to nothing, so not all of them count.
        let services = now.processes.iter().filter(|one| one.name == "svchost.exe");
        assert!(services.filter(|one| one.memory > 0).count() > 5);
    }
}
