//! A private channel between the interface (server) and its worker (client).
//!
//! The interface creates the pipe, and the pipe's access list admits only
//! SYSTEM and elevated administrators. A normal process cannot open it.

use std::fs::File;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::thread;
use std::time::{Duration, Instant};

use viro_core::error::{Result, ViroError};
use windows::Win32::Foundation::{
    ERROR_PIPE_CONNECTED, ERROR_PIPE_LISTENING, GENERIC_READ, GENERIC_WRITE, HANDLE, HLOCAL,
    LocalFree,
};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_SHARE_NONE, OPEN_EXISTING, PIPE_ACCESS_DUPLEX,
    SECURITY_ANONYMOUS, SECURITY_SQOS_PRESENT,
};
use windows::Win32::System::Com::CoCreateGuid;
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, GetNamedPipeServerProcessId,
    PIPE_NOWAIT, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
    SetNamedPipeHandleState,
};
use windows::core::{HSTRING, w};

use crate::{Context, process::Process};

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

        let descriptor = AdministratorsOnly::new()?;
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0.0,
            bInheritHandle: false.into(),
        };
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

    /// Waits for `expected` to connect and refuses any other process.
    pub fn accept(self, expected: &Process, timeout: Duration) -> Result<File> {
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
            if expected.has_exited() {
                return Err(unavailable("it closed before connecting"));
            }
            if Instant::now() >= deadline {
                return Err(unavailable("it did not connect in time"));
            }
            thread::sleep(POLL_INTERVAL);
        }

        let mut client = 0;
        // SAFETY: the pipe is open and `client` receives the result.
        unsafe { GetNamedPipeClientProcessId(raw, &mut client) }
            .context("identify the administrator process")?;
        if client != expected.id() {
            return Err(unavailable("another process tried to take its place"));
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
    let own_path = std::env::current_exe().map_err(|error| unavailable(&error.to_string()))?;
    if !same_file(&Process::open(server)?.image_path()?, &own_path) {
        return Err(unavailable("a different program asked for access"));
    }
    Ok(file)
}

fn same_file(left: &std::path::Path, right: &std::path::Path) -> bool {
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

fn pipe_path(id: &str) -> String {
    format!(r"\\.\pipe\viro-{id}")
}

fn unavailable(reason: &str) -> ViroError {
    ViroError::WorkerUnavailable {
        reason: reason.to_owned(),
    }
}

struct AdministratorsOnly(PSECURITY_DESCRIPTOR);

impl AdministratorsOnly {
    fn new() -> Result<Self> {
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: the literal is valid and `descriptor` receives an allocation
        // that Drop releases.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                w!("D:P(A;;GA;;;SY)(A;;GA;;;BA)"),
                SDDL_REVISION_1,
                &mut descriptor,
                None,
            )
        }
        .context("create a private channel")?;
        Ok(Self(descriptor))
    }
}

impl Drop for AdministratorsOnly {
    fn drop(&mut self) {
        // SAFETY: Windows allocated this with LocalAlloc, and it is freed once.
        unsafe { LocalFree(Some(HLOCAL(self.0.0))) };
    }
}
