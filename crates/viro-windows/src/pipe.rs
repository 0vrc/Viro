//! A private channel between the interface (server) and its worker (client).
//!
//! The interface creates the pipe, and the pipe's access list admits only
//! SYSTEM and elevated administrators. A normal process cannot open it.

use std::fs::File;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use viro_core::error::{Result, ViroError};
use windows::Win32::Foundation::{
    ERROR_PIPE_CONNECTED, ERROR_PIPE_LISTENING, GENERIC_READ, GENERIC_WRITE, HANDLE,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_SHARE_NONE, GetLongPathNameW,
    GetShortPathNameW, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, SECURITY_ANONYMOUS,
    SECURITY_SQOS_PRESENT,
};
use windows::Win32::System::Com::CoCreateGuid;
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, GetNamedPipeServerProcessId,
    PIPE_NOWAIT, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
    SetNamedPipeHandleState,
};
use windows::core::{HSTRING, w};

use crate::{Context, process::Process, security::Descriptor};

const BUFFER_BYTES: u32 = 64 * 1024;
const POLL_INTERVAL: Duration = Duration::from_millis(20);

pub struct PipeServer {
    id: String,
    handle: OwnedHandle,
}

impl PipeServer {
    pub fn create() -> Result<Self> {
        // SAFETY: takes no input and returns a plain value.
        let guid = unsafe { CoCreateGuid() }.context("create a private channel")?;
        let id = format!("{:032x}", guid.to_u128());

        // SAFETY: the literal is null-terminated.
        let descriptor = unsafe {
            Descriptor::parse(
                w!("D:P(A;;GA;;;SY)(A;;GA;;;BA)"),
                "create a private channel",
            )
        }?;
        let attributes = descriptor.attributes();
        // SAFETY: the name and attributes outlive the call.
        let handle = unsafe {
            CreateNamedPipeW(
                &HSTRING::from(pipe_path(&id)),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_NOWAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                BUFFER_BYTES,
                BUFFER_BYTES,
                0,
                Some(&attributes),
            )
        };
        if handle.is_invalid() {
            return Err(windows::core::Error::from_thread()).context("create a private channel");
        }
        // SAFETY: the handle was just created and nothing else owns it.
        let handle = unsafe { OwnedHandle::from_raw_handle(handle.0) };
        Ok(Self { id, handle })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// Waits for `expected` to connect and refuses any other process. Windows
    /// does not name the process of a scheduled task. Then the access list of
    /// the pipe is the check, and it admits only administrators and SYSTEM.
    pub fn accept(self, expected: Option<&Process>, timeout: Duration) -> Result<File> {
        let raw = HANDLE(self.handle.as_raw_handle());
        let deadline = Instant::now() + timeout;
        loop {
            // SAFETY: the pipe handle is open and no overlapped structure is used.
            match unsafe { ConnectNamedPipe(raw, None) } {
                Ok(()) => {}
                Err(error) if error.code() == ERROR_PIPE_CONNECTED.to_hresult() => break,
                Err(error) if error.code() == ERROR_PIPE_LISTENING.to_hresult() => {}
                Err(error) => return Err(error).context("connect to the administrator process"),
            }
            if expected.is_some_and(Process::has_exited) {
                return Err(unavailable("it closed before connecting"));
            }
            if Instant::now() >= deadline {
                return Err(unavailable("it did not connect in time"));
            }
            thread::sleep(POLL_INTERVAL);
        }

        if let Some(expected) = expected {
            let mut client = 0;
            // SAFETY: the pipe is open and `client` receives the result.
            unsafe { GetNamedPipeClientProcessId(raw, &mut client) }
                .context("identify the administrator process")?;
            if client != expected.id() {
                return Err(unavailable("another process tried to take its place"));
            }
        }

        let blocking = PIPE_READMODE_BYTE | PIPE_WAIT;
        // SAFETY: the pipe is open and `blocking` outlives the call.
        unsafe { SetNamedPipeHandleState(raw, Some(&blocking), None, None) }
            .context("connect to the administrator process")?;
        Ok(File::from(self.handle))
    }
}

/// Connects to the interface, and refuses unless it is this same program file.
pub fn connect(id: &str) -> Result<File> {
    // SAFETY: the name outlives the call. SECURITY_ANONYMOUS stops the server
    // from acting with this process's administrator rights.
    let handle = unsafe {
        CreateFileW(
            &HSTRING::from(pipe_path(id)),
            (GENERIC_READ | GENERIC_WRITE).0,
            FILE_SHARE_NONE,
            None,
            OPEN_EXISTING,
            SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS,
            None,
        )
    }
    .context("connect to VIRO")?;
    // SAFETY: the handle was just opened and nothing else owns it.
    let file = unsafe { File::from_raw_handle(handle.0) };

    let mut server = 0;
    // SAFETY: the pipe is open and `server` receives the result.
    unsafe { GetNamedPipeServerProcessId(handle, &mut server) }.context("identify VIRO")?;
    if !is_this_program(&Process::open(server)?.image_path()?)? {
        return Err(unavailable("a different program asked for access"));
    }
    Ok(file)
}

/// `other` is only compared and never opened. It can name a file on another
/// computer, which would then see this process sign in with its rights.
fn is_this_program(other: &Path) -> Result<bool> {
    let own = Process::open(std::process::id())?.image_path()?;
    let own = HSTRING::from(own.as_path());
    let (mut long, mut short) = (vec![0; 32_768], vec![0; 32_768]);
    // Windows reports a path as someone typed it, such as C:\PROGRA~1.
    // SAFETY: the path and both buffers outlive the calls.
    let lengths = unsafe {
        [
            GetLongPathNameW(&own, Some(&mut long)),
            GetShortPathNameW(&own, Some(&mut short)),
        ]
    };
    let other = other.to_string_lossy().to_lowercase();
    Ok([long, short].iter().zip(lengths).any(|(name, length)| {
        name.get(..length as usize)
            .is_some_and(|name| String::from_utf16_lossy(name).to_lowercase() == other)
    }))
}

fn pipe_path(id: &str) -> String {
    format!(r"\\.\pipe\viro-{id}")
}

fn unavailable(reason: &str) -> ViroError {
    ViroError::WorkerUnavailable {
        reason: reason.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_file_of_this_program_passes() {
        let own = std::env::current_exe().unwrap();
        let shouted = own.to_string_lossy().to_uppercase();
        assert_eq!(is_this_program(&own), Ok(true));
        assert_eq!(is_this_program(Path::new(&shouted)), Ok(true));
        assert_eq!(is_this_program(&own.with_file_name("other.exe")), Ok(false));
    }
}
