//! VIRO's own two entries. Both start the program that is running now, so
//! neither can be made to start another one.

use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use viro_core::error::{Result, ViroError};
use viro_core::mode::STARTUP;
use viro_core::own::Own;
use viro_core::resource::{Hive, Reading, Value};
use viro_core::startup::{StartupItem, StartupSource};
use windows::Win32::Storage::FileSystem::{FILE_ADD_FILE, FILE_FLAG_BACKUP_SEMANTICS};
use windows::Win32::System::TaskScheduler::{
    IExecAction, IRegisteredTask, TASK_CREATE, TASK_LOGON_SERVICE_ACCOUNT, TASK_LOGON_TYPE,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::FOLDERID_ProgramFiles;
use windows::core::{BSTR, Interface};

use super::{Windows, registry, task};
use crate::Context;
use crate::com::Apartment;
use crate::elevation::is_elevated;
use crate::storage::known_folder;

const NAME: &str = "VIRO";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where Task Manager keeps its own switch for the entry.
const SWITCH: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

const TASK: &str = "VIRO Memory";
/// SYSTEM and administrators have full control. Someone who is signed in can
/// read the task and start it.
const TASK_ACCESS: &str = "O:BAG:BAD:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;FRFX;;;IU)";

/// Why this program cannot have the entry.
pub fn check(entry: Own, value: &Value) -> Result<()> {
    if entry == Own::MemoryTask && *value == Value::Flag(true) && !is_installed(&program()?) {
        return Err(ViroError::Unsupported {
            reason:
                "This works only for VIRO in Program Files, where no other program can replace it"
                    .into(),
        });
    }
    Ok(())
}

pub fn read(entry: Own) -> Result<Reading> {
    let program = program()?;
    let on = match entry {
        Own::Startup => starts_with_windows(&program)?,
        Own::MemoryTask => {
            let _com = Apartment::multi();
            task::open(TASK)?.is_some_and(|task| cleans_memory(&task, &program).unwrap_or(false))
        }
    };
    Ok(Reading::Value(Value::Flag(on)))
}

pub fn write(entry: Own, on: bool) -> Result<()> {
    // An undo comes here without the review, so the check is made again.
    check(entry, &Value::Flag(on))?;
    let program = program()?;
    match entry {
        Own::Startup => {
            let command = if on {
                Value::Text(command(&program).into())
            } else {
                Value::Absent
            };
            registry::write(Hive::CurrentUser, RUN, NAME, &command)?;
            registry::write(Hive::CurrentUser, SWITCH, NAME, &Value::Absent)
        }
        Own::MemoryTask => {
            let _com = Apartment::multi();
            remove_task()?;
            if on { create_task(&program) } else { Ok(()) }
        }
    }
}

/// Removes both entries, whatever the history says, so that nothing starts a
/// program that is gone.
pub fn remove() -> Result<()> {
    let task = write(Own::MemoryTask, false);
    write(Own::Startup, false).and(task)
}

/// Starts the memory task. `pipe` is the one thing it is told.
pub fn start_memory_task(pipe: &str) -> Result<()> {
    let _com = Apartment::multi();
    let task = task::open(TASK)?.ok_or_else(|| ViroError::Unsupported {
        reason: "VIRO's scheduled task is gone".into(),
    })?;
    // SAFETY: the task is a live COM object and the argument outlives the call.
    unsafe { task.Run(&VARIANT::from(BSTR::from(pipe))) }
        .context("start VIRO's scheduled task")
        .map(|_| ())
}

/// This program's file. The text is the same however someone started it.
fn program() -> Result<PathBuf> {
    let file = std::env::current_exe().and_then(|file| {
        let full = file.canonicalize()?;
        let plain = full.to_str().and_then(|full| full.strip_prefix(r"\\?\"));
        Ok(match plain {
            Some(plain) if !plain.starts_with("UNC") => PathBuf::from(plain),
            _ => file,
        })
    });
    file.map_err(|error| ViroError::Unsupported {
        reason: format!("VIRO cannot find its own file: {error}"),
    })
}

fn command(program: &Path) -> String {
    format!("\"{}\" {STARTUP}", program.display())
}

fn starts_with_windows(program: &Path) -> Result<bool> {
    let item = StartupItem {
        source: StartupSource::UserRun,
        name: NAME.into(),
    };
    Ok(
        registry::text(Hive::CurrentUser, RUN, NAME)?.as_deref() == Some(&command(program))
            && item.is_enabled(&Windows)?,
    )
}

/// Only administrators can change files in Program Files. Anywhere else, another
/// program could put itself in VIRO's place and be started as SYSTEM.
fn is_installed(program: &Path) -> bool {
    let Some(folder) = program.parent() else {
        return false;
    };
    known_folder(&FOLDERID_ProgramFiles).is_ok_and(|all| folder.starts_with(all))
        // Some programs open their folder there to everyone. An administrator
        // can write to all of them, so only a normal process can tell.
        && (is_elevated().unwrap_or(false) || !can_add_files(folder))
}

/// Asks Windows for the right to add a file, and adds none.
fn can_add_files(folder: &Path) -> bool {
    OpenOptions::new()
        .access_mode(FILE_ADD_FILE.0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
        .open(folder)
        .is_ok()
}

/// True for the task VIRO makes. Only an administrator can register one with a
/// service account, so nobody else can pass theirs off as this one.
fn cleans_memory(task: &IRegisteredTask, program: &Path) -> windows::core::Result<bool> {
    let mut logon = TASK_LOGON_TYPE::default();
    let mut path = BSTR::new();
    // SAFETY: plain calls on live COM objects, and every output outlives its call.
    unsafe {
        let definition = task.Definition()?;
        definition.Principal()?.LogonType(&mut logon)?;
        let action = definition.Actions()?.get_Item(1)?;
        action.cast::<IExecAction>()?.Path(&mut path)?;
        Ok(task.Enabled()?.as_bool()
            && logon == TASK_LOGON_SERVICE_ACCOUNT
            && Path::new(&path.to_string()) == program)
    }
}

fn remove_task() -> Result<()> {
    // SAFETY: the string outlives the call.
    match unsafe { task::root()?.DeleteTask(&BSTR::from(TASK), 0) } {
        Err(error) if !registry::is_missing(&error) => {
            Err(error).context("remove VIRO's scheduled task")
        }
        _ => Ok(()),
    }
}

fn create_task(program: &Path) -> Result<()> {
    let none = VARIANT::default();
    // Creating fails when a task with this name exists. Taking one over could
    // leave its first owner in control of it.
    // SAFETY: every string outlives the call.
    unsafe {
        task::root()?.RegisterTask(
            &BSTR::from(TASK),
            &BSTR::from(task_definition(program)),
            TASK_CREATE.0,
            &none,
            &none,
            TASK_LOGON_SERVICE_ACCOUNT,
            &VARIANT::from(BSTR::from(TASK_ACCESS)),
        )
    }
    .context("create VIRO's scheduled task")
    .map(|_| ())
}

/// It has no trigger, so it runs only when VIRO starts it. It holds only the two
/// privileges that cleaning needs. A second start waits for the first to end.
fn task_definition(program: &Path) -> String {
    let program = program
        .display()
        .to_string()
        .replace('&', "&amp;")
        .replace('<', "&lt;");
    format!(
        r#"<Task version="1.3" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>VIRO</Author>
    <Description>Cleans memory when VIRO asks for it. It can do nothing else. To remove it, switch off "Clean memory without a prompt" in VIRO.</Description>
  </RegistrationInfo>
  <Principals>
    <Principal id="System">
      <UserId>S-1-5-18</UserId>
      <RunLevel>HighestAvailable</RunLevel>
      <RequiredPrivileges>
        <Privilege>SeIncreaseQuotaPrivilege</Privilege>
        <Privilege>SeProfileSingleProcessPrivilege</Privilege>
      </RequiredPrivileges>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>Queue</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT5M</ExecutionTimeLimit>
  </Settings>
  <Actions Context="System">
    <Exec>
      <Command>{program}</Command>
      <Arguments>memory --pipe $(Arg0)</Arguments>
    </Exec>
  </Actions>
</Task>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_closed_folder_in_program_files_counts_as_installed() {
        let folder = known_folder(&FOLDERID_ProgramFiles).unwrap();
        assert!(is_installed(&folder.join(r"Common Files\viro.exe")));
        assert!(!is_installed(Path::new(r"C:\Windows\viro.exe")));
        assert!(!is_installed(&program().unwrap()));
        assert!(can_add_files(&std::env::temp_dir()));
    }

    /// This test runs from the build folder, which any program can write to.
    #[test]
    fn a_program_outside_program_files_gets_no_task() {
        assert!(check(Own::MemoryTask, &Value::Flag(true)).is_err());
        assert!(write(Own::MemoryTask, true).is_err());
        assert_eq!(check(Own::MemoryTask, &Value::Flag(false)), Ok(()));
        assert_eq!(check(Own::Startup, &Value::Flag(true)), Ok(()));
    }

    #[test]
    fn windows_starts_this_program_and_says_so() {
        assert_eq!(
            command(Path::new(r"C:\Program Files\VIRO\viro.exe")),
            r#""C:\Program Files\VIRO\viro.exe" --startup"#
        );
    }

    #[test]
    fn the_task_names_only_this_program() {
        let text = task_definition(Path::new(r"C:\Program Files\A & B\viro.exe"));
        assert!(text.contains(r"<Command>C:\Program Files\A &amp; B\viro.exe</Command>"));
        assert!(text.contains("<Arguments>memory --pipe $(Arg0)</Arguments>"));
        assert_eq!(text.matches("<Exec>").count(), 1);
        assert_eq!(text.matches("<Privilege>").count(), 2);
        assert!(!text.contains("<Triggers>"));
    }
}
