use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::PathBuf;

use viro_core::error::Result;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW, WaitForSingleObject,
};
use windows::core::{Owned, PWSTR};

use crate::Context;

#[derive(Debug)]
pub struct Process(OwnedHandle);

impl Process {
    /// # Safety
    /// `handle` must be an open process handle that nothing else will close.
    pub(crate) unsafe fn from_handle(handle: HANDLE) -> Self {
        // SAFETY: guaranteed by the caller.
        Self(unsafe { OwnedHandle::from_raw_handle(handle.0) })
    }

    pub fn open(id: u32) -> Result<Self> {
        // SAFETY: takes no pointers, and the new handle is owned by `Self`.
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id)
                .context("identify a process")?;
            Ok(Self::from_handle(handle))
        }
    }

    pub fn id(&self) -> u32 {
        // SAFETY: the handle is open for as long as `self` lives.
        unsafe { GetProcessId(self.raw()) }
    }

    pub fn has_exited(&self) -> bool {
        // SAFETY: the handle is open for as long as `self` lives.
        unsafe { WaitForSingleObject(self.raw(), 0) == WAIT_OBJECT_0 }
    }

    pub fn image_path(&self) -> Result<PathBuf> {
        let mut buffer = vec![0u16; 32_768];
        let mut length = buffer.len() as u32;
        // SAFETY: `buffer` holds `length` characters and outlives the call.
        unsafe {
            QueryFullProcessImageNameW(
                self.raw(),
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut length,
            )
        }
        .context("read a process path")?;
        Ok(String::from_utf16_lossy(&buffer[..length as usize]).into())
    }

    pub(crate) fn raw(&self) -> HANDLE {
        HANDLE(self.0.as_raw_handle())
    }
}

/// The file names of every running program.
pub(crate) fn running() -> Result<Vec<String>> {
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut names = Vec::new();
    // SAFETY: the entry states its own size, and the snapshot is closed on return.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
            .map(|snapshot| Owned::new(snapshot))
            .context("list the running programs")?;
        let mut next = Process32FirstW(*snapshot, &mut entry);
        while next.is_ok() {
            names.push(crate::wide_text(&entry.szExeFile));
            next = Process32NextW(*snapshot, &mut entry);
        }
    }
    Ok(names)
}
