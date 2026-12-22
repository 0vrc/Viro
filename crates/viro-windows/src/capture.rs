//! Records frame times with Intel's PresentMon, which listens to events that
//! Windows already produces. Nothing is added to the game.

use std::fs::File;
use std::io::Read;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use sha2::{Digest, Sha256};
use viro_core::error::{Result, ViroError};
use viro_core::measure::{Capture, captures};
use windows::Win32::Storage::FileSystem::FILE_SHARE_READ;
use windows::Win32::System::Diagnostics::Debug::MessageBeep;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::WindowsAndMessaging::MB_OK;

use crate::tools::decode;

/// PresentMon 2.6.1, as published at github.com/GameTechDev/PresentMon.
const HASH: &str = "809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a";
const PROGRAM: &str = "PresentMon.exe";

pub fn record(seconds: u32) -> Result<Vec<Capture>> {
    let program = std::env::current_exe()
        .ok()
        .and_then(|viro| Some(viro.parent()?.join(PROGRAM)))
        .filter(|program| program.is_file())
        .ok_or_else(|| unsupported("Measuring needs PresentMon.exe in VIRO's folder"))?;
    // Holding the file open stops anyone from replacing it between the check and
    // the start. This process may be elevated, and a portable copy of VIRO can
    // sit in a folder that any program can write to.
    let _held = verify(&program)?;
    let output = Command::new(&program)
        .args(["--output_stdout", "--no_console_stats"])
        .args(["--session_name", "VIRO", "--stop_existing_session"])
        .args(["--timed", &seconds.clamp(5, 120).to_string()])
        .arg("--terminate_after_timed")
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
        .map_err(|error| unsupported(&format!("PresentMon could not start: {error}")))?;
    if !output.status.success() {
        let reason = decode(&output.stderr);
        let reason = reason
            .lines()
            .find_map(|line| line.trim().strip_prefix("error: "))
            .map(|reason| reason.trim_end_matches('.'));
        return Err(unsupported(&format!(
            "PresentMon could not record: {}",
            reason.unwrap_or("it gave no reason")
        )));
    }
    captures(&decode(&output.stdout))
}

fn verify(program: &Path) -> Result<File> {
    let failed = |error: std::io::Error| unsupported(&format!("PresentMon is unreadable: {error}"));
    let mut file = File::options()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .open(program)
        .map_err(failed)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(failed)?;
    let hash: String = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if hash == HASH {
        Ok(file)
    } else {
        Err(unsupported(
            "PresentMon.exe is not the file VIRO came with, so it was not started",
        ))
    }
}

/// Tells someone who is looking at a game that recording starts or ends.
pub fn beep() {
    // SAFETY: takes no pointers.
    let _ = unsafe { MessageBeep(MB_OK) };
}

fn unsupported(reason: &str) -> ViroError {
    ViroError::Unsupported {
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_published_presentmon_may_run() {
        let bundled = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(r"..\..\src-tauri\resources")
            .join(PROGRAM);
        let held = verify(&bundled).unwrap();
        // While VIRO holds it, nobody can open it for writing.
        assert!(File::options().write(true).open(&bundled).is_err());
        drop(held);

        let other = std::env::current_exe().unwrap();
        assert!(verify(&other).is_err());
    }
}
