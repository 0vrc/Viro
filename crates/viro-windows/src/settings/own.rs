//! VIRO's own two entries. Both start the program that is running now, so
//! neither can be made to start another one.

use std::fs::OpenOptions;
use std::io::ErrorKind;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use viro_core::error::{Result, ViroError};
use viro_core::mode::STARTUP;
use viro_core::own::Own;
use viro_core::resource::{Hive, Reading, Value};
use viro_core::startup::{StartupItem, StartupSource};
use windows::Win32::Storage::FileSystem::{
    FILE_ACCESS_RIGHTS, FILE_APPEND_DATA, FILE_FLAG_BACKUP_SEMANTICS, FILE_WRITE_ATTRIBUTES,
    FILE_WRITE_DATA, WRITE_DAC, WRITE_OWNER,
};
use windows::Win32::System::TaskScheduler::{
    IExecAction, IRegisteredTask, TASK_CREATE, TASK_CREATION, TASK_LOGON_SERVICE_ACCOUNT,
    TASK_LOGON_TYPE,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::FOLDERID_ProgramFiles;
use windows::core::{BSTR, Interface};

use super::{Windows, registry, task};
use crate::Context;
use crate::com::Apartment;
use crate::elevation::without_elevation;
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
            if on {
                // Creating fails when a task with this name exists. Taking one
                // over could leave its first owner in control of it.
                register_task(&program, TASK_CREATE)
            } else {
                Ok(())
            }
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

/// Program Files is closed to normal programs, but a file that was moved there
/// keeps its old permissions, and some programs open their folder to everyone.
/// Then another program could put itself in VIRO's place and run as SYSTEM.
fn is_installed(program: &Path) -> bool {
    known_folder(&FOLDERID_ProgramFiles).is_ok_and(|all| {
        let mut paths = program
            .ancestors()
            .take_while(|path| path.starts_with(&all));
        program.starts_with(&all) && without_elevation(|| paths.all(is_closed)).unwrap_or(false)
    })
}

/// Asks Windows for the right to change a file or a folder, and changes nothing.
/// Any answer but "denied" is a yes. A program that runs is "in use", for example.
fn is_closed(path: &Path) -> bool {
    // On a folder, the first two are the rights to add files and folders. Each
    // of the others is enough to get them.
    const RIGHTS: [FILE_ACCESS_RIGHTS; 5] = [
        FILE_WRITE_DATA,
        FILE_APPEND_DATA,
        FILE_WRITE_ATTRIBUTES,
        WRITE_DAC,
        WRITE_OWNER,
    ];
    RIGHTS.iter().all(|right| {
        OpenOptions::new()
            .access_mode(right.0)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
            .open(path)
            .is_err_and(|error| error.kind() == ErrorKind::PermissionDenied)
    })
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

fn register_task(program: &Path, how: TASK_CREATION) -> Result<()> {
    let none = VARIANT::default();
    // SAFETY: every string outlives the call.
    unsafe {
        task::root()?.RegisterTask(
            &BSTR::from(TASK),
            &BSTR::from(task_definition(program)),
            how.0,
            &none,
            &none,
            TASK_LOGON_SERVICE_ACCOUNT,
            &VARIANT::from(BSTR::from(TASK_ACCESS)),
        )
    }
    .context("create VIRO's scheduled task")
    .map(|_| ())
}

/// It has no trigger, so it runs only when VIRO starts it. A second start waits
/// for the first to end. Windows refuses a list of privileges for SYSTEM.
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
    use windows::Win32::System::TaskScheduler::TASK_VALIDATE_ONLY;

    use super::*;

    /// On GitHub this runs as administrator, who can write to all of them.
    #[test]
    fn only_a_program_that_nobody_can_replace_counts_as_installed() {
        let all = known_folder(&FOLDERID_ProgramFiles).unwrap();
        assert!(is_installed(&all.join(r"Internet Explorer\iexplore.exe")));
        assert!(!is_installed(Path::new(r"C:\Windows\explorer.exe")));
        assert!(!is_installed(&all.join("missing.exe")));

        let mine = std::env::temp_dir().join(format!("viro-own-{}.exe", std::process::id()));
        std::fs::write(&mine, "").unwrap();
        let closed = without_elevation(|| (is_closed(&mine), is_closed(&std::env::temp_dir())));
        std::fs::remove_file(&mine).unwrap();
        assert_eq!(closed, Ok((false, false)));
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
        assert!(!text.contains("<Triggers>"));
    }

    /// Windows only checks the text here. It registers no task and returns none,
    /// which shows up as an error with the code for success.
    #[test]
    fn windows_accepts_the_task() {
        let _com = Apartment::multi();
        let program = Path::new(r"C:\Program Files\A & B\viro.exe");
        let answer = register_task(program, TASK_VALIDATE_ONLY);
        assert!(
            matches!(answer, Err(ViroError::Windows { code: 0, .. })),
            "{answer:?}"
        );
    }
}
