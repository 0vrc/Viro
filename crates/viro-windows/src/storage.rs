//! Where VIRO keeps its history.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use viro_core::error::{Result, ViroError};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Security::Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT};
use windows::Win32::Security::{
    DACL_SECURITY_INFORMATION, IsWellKnownSid, OWNER_SECURITY_INFORMATION,
    PROTECTED_DACL_SECURITY_INFORMATION, PSID, SetFileSecurityW, WinBuiltinAdministratorsSid,
    WinLocalSystemSid,
};
use windows::Win32::Storage::FileSystem::{
    CreateDirectoryW, FILE_ATTRIBUTE_REPARSE_POINT, GetFileAttributesW, INVALID_FILE_ATTRIBUTES,
};
use windows::Win32::UI::Shell::{
    FOLDERID_LocalAppData, FOLDERID_ProgramData, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
};
use windows::core::{GUID, HSTRING, w};

use crate::{Context, check, security::Descriptor};

const HISTORY: &str = "history.jsonl";
const PROTECT: &str = "protect VIRO's history folder";

/// History of changes to the current user's settings.
pub fn user_history() -> Result<PathBuf> {
    let folder = known_folder(&FOLDERID_LocalAppData)?.join("VIRO");
    std::fs::create_dir_all(&folder).map_err(|error| ViroError::History {
        reason: error.to_string(),
    })?;
    Ok(folder.join(HISTORY))
}

/// History of changes to this PC. Only administrators can write there.
pub fn machine_history() -> Result<PathBuf> {
    Ok(machine_folder()?.join(HISTORY))
}

fn machine_folder() -> Result<PathBuf> {
    Ok(known_folder(&FOLDERID_ProgramData)?.join("VIRO"))
}

/// Makes sure only administrators can change the machine history. Any user may
/// create folders in ProgramData, so a folder that is already there is trusted
/// only when administrators own it. Call this from the elevated process.
pub fn protect_machine_folder() -> Result<PathBuf> {
    let folder = machine_folder()?;
    protect_folder(&folder)?;
    Ok(folder.join(HISTORY))
}

fn protect_folder(folder: &Path) -> Result<()> {
    if exists(folder) && !is_trusted(folder)? {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        let aside = folder.with_extension(format!("untrusted-{now}"));
        std::fs::rename(folder, aside).map_err(|error| ViroError::History {
            reason: format!("the folder in ProgramData belongs to another account: {error}"),
        })?;
    }
    let descriptor = administrators_write()?;
    let name = HSTRING::from(folder);
    if exists(folder) {
        // SAFETY: the name and descriptor outlive the call.
        unsafe {
            SetFileSecurityW(
                &name,
                DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                descriptor.0,
            )
        }
        .ok()
        .context(PROTECT)
    } else {
        let attributes = descriptor.attributes();
        // SAFETY: the name and attributes outlive the call. Creating fails if
        // someone else made the folder in the meantime.
        unsafe { CreateDirectoryW(&name, Some(&attributes)) }.context(PROTECT)
    }
}

/// Owned by administrators. SYSTEM and administrators have full control, and
/// everyone else on this PC can read.
fn administrators_write() -> Result<Descriptor> {
    // SAFETY: the literal is null-terminated.
    unsafe {
        Descriptor::parse(
            w!("O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FRFX;;;BU)"),
            PROTECT,
        )
    }
}

fn exists(path: &Path) -> bool {
    attributes(path) != INVALID_FILE_ATTRIBUTES
}

fn attributes(path: &Path) -> u32 {
    // SAFETY: the name outlives the call.
    unsafe { GetFileAttributesW(&HSTRING::from(path)) }
}

fn is_trusted(folder: &Path) -> Result<bool> {
    if attributes(folder) & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
        return Ok(false);
    }
    let mut owner = PSID::default();
    let mut descriptor = Descriptor::empty();
    // SAFETY: the outputs outlive the call, and `descriptor` frees the result.
    let error = unsafe {
        GetNamedSecurityInfoW(
            &HSTRING::from(folder),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(&mut owner),
            None,
            None,
            None,
            &mut descriptor.0,
        )
    };
    debug_assert!(error != ERROR_SUCCESS || !owner.is_invalid());
    check(error, PROTECT)?;
    // SAFETY: `owner` points into the descriptor, which is still alive.
    Ok(unsafe {
        IsWellKnownSid(owner, WinBuiltinAdministratorsSid).as_bool()
            || IsWellKnownSid(owner, WinLocalSystemSid).as_bool()
    })
}

pub(crate) fn known_folder(id: &GUID) -> Result<PathBuf> {
    // SAFETY: the returned string is copied and then freed once.
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).context("find a folder")?;
        let text = path.to_string().unwrap_or_default();
        windows::Win32::System::Com::CoTaskMemFree(Some(path.0.cast()));
        Ok(text.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elevation::is_elevated;

    #[test]
    fn a_folder_someone_else_prepared_is_set_aside() {
        if !is_elevated().unwrap() {
            eprintln!("skipped: needs an elevated terminal");
            return;
        }
        let parent = std::env::temp_dir().join(format!("viro-storage-{}", std::process::id()));
        let elsewhere = parent.join("elsewhere");
        let folder = parent.join("VIRO");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("planted"), "x").unwrap();
        let linked = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([&folder, &elsewhere])
            .output()
            .unwrap();
        assert!(linked.status.success());
        assert!(!is_trusted(&folder).unwrap());

        protect_folder(&folder).unwrap();
        assert!(is_trusted(&folder).unwrap());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
        assert!(elsewhere.join("planted").exists());

        std::fs::write(folder.join("kept"), "x").unwrap();
        protect_folder(&folder).unwrap();
        assert!(folder.join("kept").exists());
        std::fs::remove_dir_all(&parent).unwrap();
    }
}
