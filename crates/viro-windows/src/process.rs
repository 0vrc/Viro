use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::PathBuf;

use viro_core::error::Result;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    GetProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW, WaitForSingleObject,
};
use windows::core::PWSTR;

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
