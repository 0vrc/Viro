//! Runs the repair tools that come with Windows.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

use viro_core::error::{Result, ViroError};
use viro_core::jobs::{Tool, ToolResult};
use windows::Win32::Globalization::{CP_OEMCP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar};
use windows::Win32::System::RestartManager::{
    RM_UNIQUE_PROCESS, RmEndSession, RmForceShutdown, RmRegisterResources, RmRestart, RmShutdown,
    RmStartSession,
};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::Shell::FOLDERID_System;
use windows::core::PWSTR;

use crate::check;
use crate::facts::explorer;
use crate::storage::known_folder;

pub fn run(tool: Tool) -> Result<ToolResult> {
    match tool {
        Tool::RestartExplorer => restart_explorer(),
        Tool::FlushDns => windows_tool("ipconfig.exe", &["/flushdns"]),
        Tool::CheckFiles => windows_tool("sfc.exe", &["/scannow"]),
        Tool::RepairImage => dism("/restorehealth"),
        // Defrag exits with 0 even when it could not optimize a drive.
        Tool::OptimizeDrives => windows_tool("defrag.exe", &["/c", "/o"]).map(|result| {
            let succeeded = result.succeeded && !result.output.iter().any(|line| names_error(line));
            ToolResult {
                succeeded,
                ..result
            }
        }),
        Tool::CleanComponents => dism("/startcomponentcleanup"),
        Tool::ScanDisk => windows_tool("chkdsk.exe", &["/scan"]),
        Tool::ResetNetwork => windows_tool("netsh.exe", &["winsock", "reset"]).map(|result| {
            let needs_restart = result.succeeded;
            ToolResult {
                needs_restart,
                ..result
            }
        }),
    }
}

/// Windows ends a failure with its code, such as `(0x8900002A)`, in every language.
fn names_error(line: &str) -> bool {
    line.trim_end().ends_with(')')
        && line
            .rsplit_once("(0x")
            .is_some_and(|(_, code)| code.starts_with(['8', 'C', 'c']))
}

fn dism(action: &str) -> Result<ToolResult> {
    windows_tool("dism.exe", &["/online", "/cleanup-image", action])
}

/// Starts a program from System32 by its full path, so nothing else can take
/// its place.
fn windows_tool(program: &str, arguments: &[&str]) -> Result<ToolResult> {
    const RESTART_REQUIRED: i32 = 3010;
    const SHOWN: usize = 12;
    let folder: PathBuf = known_folder(&FOLDERID_System)?;
    let output = Command::new(folder.join(program))
        .args(arguments)
        .current_dir(&folder)
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
        .map_err(|error| ViroError::Unsupported {
            reason: format!("{program} could not start: {error}"),
        })?;
    let code = output.status.code().unwrap_or(-1);
    let lines = lines(&decode(&output.stdout));
    Ok(ToolResult {
        succeeded: code == 0 || code == RESTART_REQUIRED,
        needs_restart: code == RESTART_REQUIRED,
        output: lines[lines.len().saturating_sub(SHOWN)..].to_vec(),
    })
}

/// `sfc` prints UTF-16, and the others print in the console's old code page.
pub(crate) fn decode(bytes: &[u8]) -> String {
    let zeros = bytes.iter().skip(1).step_by(2).filter(|byte| **byte == 0);
    if !bytes.is_empty() && zeros.count() * 4 > bytes.len() {
        let units: Vec<u16> = bytes
            .as_chunks()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    let mut wide = vec![0; bytes.len()];
    // SAFETY: both buffers outlive the call. One byte never becomes more than
    // one unit, so the result always fits.
    let length = unsafe {
        MultiByteToWideChar(
            CP_OEMCP,
            MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0),
            bytes,
            Some(&mut wide),
        )
    };
    String::from_utf16_lossy(&wide[..length.max(0) as usize])
}

/// What was printed, without progress counters and empty lines.
fn lines(text: &str) -> Vec<String> {
    text.split(['\n', '\r'])
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.contains('%'))
        .map(str::to_owned)
        .collect()
}

/// Uses the same service as installers, which asks Explorer to save and close,
/// then starts it again for the same user.
fn restart_explorer() -> Result<ToolResult> {
    const ACTION: &str = "restart Explorer";
    let (id, started) = explorer().ok_or_else(|| ViroError::Unsupported {
        reason: "Explorer is not running".into(),
    })?;
    let shell = RM_UNIQUE_PROCESS {
        dwProcessId: id,
        ProcessStartTime: started,
    };
    let mut session = 0;
    let mut key = [0; 33];
    // SAFETY: the key has the size that the documentation asks for, every other
    // pointer outlives its call, and the session is always ended.
    unsafe {
        check(
            RmStartSession(&mut session, None, PWSTR(key.as_mut_ptr())),
            ACTION,
        )?;
        let closed = check(
            RmRegisterResources(session, None, Some(&[shell]), None),
            ACTION,
        )
        .and_then(|()| check(RmShutdown(session, RmForceShutdown.0 as u32, None), ACTION));
        let restarted = check(RmRestart(session, None, None), ACTION);
        let _ = RmEndSession(session);
        closed.and(restarted)?;
    }
    Ok(ToolResult {
        succeeded: true,
        needs_restart: false,
        output: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_text_formats_are_read() {
        let wide: Vec<u8> = "No errors.\r\n"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(decode(&wide), "No errors.\r\n");
        assert_eq!(decode(b"No errors."), "No errors.");
        assert_eq!(decode(b""), "");
    }

    #[test]
    fn an_error_code_at_the_end_of_a_line_is_a_failure() {
        assert!(names_error(
            "The operation requested is not supported by the hardware backing the volume. (0x8900002A)"
        ));
        assert!(!names_error("Invoking retrim on (C:)..."));
        assert!(!names_error(
            "The operation completed successfully. (0x00000000)"
        ));
    }

    #[test]
    fn progress_is_left_out() {
        let text = "Start\r\n\r\n Verification 1% complete.\rVerification 2%\r\nDone.\r\n";
        assert_eq!(lines(text), ["Start", "Done."]);
    }

    #[test]
    fn a_harmless_tool_runs_and_reports() {
        // Only shows its help text.
        let result = windows_tool("ipconfig.exe", &["/?"]).unwrap();
        assert!(result.output.len() > 3);
    }
}
