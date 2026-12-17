//! Lists the programs that start with Windows. Changes nothing.

use std::path::Path;

use viro_core::error::Result;
use viro_core::resource::{Reading, System, Value};
use viro_core::startup::{StartupEntry, StartupItem, StartupSource, warning};
use windows::Win32::System::Com::CLSCTX_INPROC_SERVER;
use windows::Win32::System::Com::CoCreateInstance;
use windows::Win32::System::TaskScheduler::{
    IExecAction, IRegisteredTask, ITaskFolder, ITaskService, TASK_ENUM_HIDDEN, TASK_TRIGGER_BOOT,
    TASK_TRIGGER_LOGON, TASK_TRIGGER_TYPE2, TaskScheduler,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup};
use windows::core::{BSTR, Interface};

use crate::Context;
use crate::apps::display_name;
use crate::com::Apartment;
use crate::settings::registry;
use crate::storage::known_folder;

/// `system` supplies the on and off states, so a dry run shows its own changes.
pub fn entries(
    system: &impl System,
    is_changed: impl Fn(&str) -> bool,
) -> Result<Vec<StartupEntry>> {
    let mut found = Vec::new();
    for source in [
        StartupSource::UserRun,
        StartupSource::MachineRun,
        StartupSource::MachineRun32,
    ] {
        found.extend(run_list(source)?);
    }
    found.extend(folder(
        StartupSource::UserFolder,
        &known_folder(&FOLDERID_Startup)?,
    ));
    found.extend(folder(
        StartupSource::MachineFolder,
        &known_folder(&FOLDERID_CommonStartup)?,
    ));
    found.extend(store_apps()?);
    // The list is still useful when the task service does not answer.
    found.extend(tasks().unwrap_or_default());

    let mut entries: Vec<StartupEntry> = found
        .into_iter()
        .filter(|program| !program.item.is_protected())
        .filter_map(|program| {
            let subject = program.item.subject();
            Some(StartupEntry {
                // Not readable means an organisation controls it, or it is gone.
                warning: warning(&program.title, &program.command),
                enabled: program.item.is_enabled(system).ok()?,
                changed: is_changed(&subject),
                subject,
                item: program.item,
                title: program.title,
                command: program.command,
            })
        })
        .collect();
    entries.sort_by_key(|entry| entry.title.to_lowercase());
    Ok(entries)
}

struct Program {
    item: StartupItem,
    title: String,
    command: String,
}

fn run_list(source: StartupSource) -> Result<Vec<Program>> {
    let Some((hive, path)) = source.list() else {
        return Ok(Vec::new());
    };
    let Some(key) = registry::open(hive, path)? else {
        return Ok(Vec::new());
    };
    let values = key.values().context("read the startup list")?;
    Ok(values
        .filter(|(name, _)| !name.is_empty())
        .map(|(name, value)| Program {
            item: StartupItem {
                source,
                name: name.clone(),
            },
            title: name,
            command: String::try_from(value).unwrap_or_default(),
        })
        .collect())
}

fn folder(source: StartupSource, path: &Path) -> Vec<Program> {
    let Ok(files) = std::fs::read_dir(path) else {
        return Vec::new();
    };
    files
        .flatten()
        .filter(|file| file.file_type().is_ok_and(|kind| kind.is_file()))
        .filter(|file| !file.file_name().eq_ignore_ascii_case("desktop.ini"))
        .map(|file| Program {
            item: StartupItem {
                source,
                name: file.file_name().to_string_lossy().into_owned(),
            },
            title: file
                .path()
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            command: file.path().display().to_string(),
        })
        .collect()
}

fn store_apps() -> Result<Vec<Program>> {
    let source = StartupSource::StoreApp;
    let Some((hive, path)) = source.list() else {
        return Ok(Vec::new());
    };
    let Some(families) = registry::open(hive, path)? else {
        return Ok(Vec::new());
    };
    let mut found = Vec::new();
    for family in families.keys().context("list the Store apps")? {
        let Some(app) = registry::open(hive, &format!(r"{path}\{family}"))? else {
            continue;
        };
        for task in app.keys().context("list the Store apps")? {
            let name = format!(r"{family}\{task}");
            let state = registry::read(hive, &format!(r"{path}\{name}"), "State");
            if !matches!(state, Ok(Reading::Value(Value::Number(_)))) {
                continue;
            }
            // Windows keeps records of apps that are gone.
            let Some(title) = display_name(&family) else {
                continue;
            };
            found.push(Program {
                item: StartupItem { source, name },
                title,
                command: String::new(),
            });
        }
    }
    Ok(found)
}

const TASKS: &str = "list the scheduled tasks";

/// Tasks that run at sign-in or at start, outside Microsoft's own folder.
fn tasks() -> Result<Vec<Program>> {
    let _com = Apartment::multi();
    // SAFETY: the apartment lives until this function returns.
    let service: ITaskService =
        unsafe { CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER) }.context(TASKS)?;
    let local = VARIANT::default();
    // SAFETY: empty arguments mean this PC and the current user.
    let root = unsafe {
        service
            .Connect(&local, &local, &local, &local)
            .and_then(|()| service.GetFolder(&BSTR::from(r"\")))
    }
    .context(TASKS)?;
    let mut found = Vec::new();
    tasks_in(&root, &mut found).context(TASKS)?;
    Ok(found)
}

fn tasks_in(folder: &ITaskFolder, found: &mut Vec<Program>) -> windows::core::Result<()> {
    // SAFETY: plain calls on live COM objects. Items are counted from one.
    unsafe {
        let tasks = folder.GetTasks(TASK_ENUM_HIDDEN.0)?;
        for index in 1..=tasks.Count()? {
            let task = tasks.get_Item(&VARIANT::from(index))?;
            if let Ok(Some(program)) = startup_task(&task) {
                found.push(program);
            }
        }
        let folders = folder.GetFolders(0)?;
        for index in 1..=folders.Count()? {
            let folder = folders.get_Item(&VARIANT::from(index))?;
            if folder.Path()? != r"\Microsoft" {
                tasks_in(&folder, found)?;
            }
        }
    }
    Ok(())
}

fn startup_task(task: &IRegisteredTask) -> windows::core::Result<Option<Program>> {
    // SAFETY: plain calls on live COM objects, and every output outlives its call.
    unsafe {
        let definition = task.Definition()?;
        let triggers = definition.Triggers()?;
        let mut count = 0;
        triggers.Count(&mut count)?;
        let mut at_start = false;
        for index in 1..=count {
            let mut kind = TASK_TRIGGER_TYPE2::default();
            triggers.get_Item(index)?.Type(&mut kind)?;
            at_start |= kind == TASK_TRIGGER_LOGON || kind == TASK_TRIGGER_BOOT;
        }
        if !at_start {
            return Ok(None);
        }
        let mut command = BSTR::new();
        if let Ok(action) = definition
            .Actions()
            .and_then(|actions| actions.get_Item(1))
            .and_then(|action| action.cast::<IExecAction>())
        {
            action.Path(&mut command)?;
        }
        let path = task.Path()?.to_string();
        Ok(Some(Program {
            title: short_name(&path).to_owned(),
            command: command.to_string(),
            item: StartupItem {
                source: StartupSource::Task,
                name: path,
            },
        }))
    }
}

/// The task's own name, without the id that some programs add to it.
fn short_name(path: &str) -> &str {
    let name = path.rsplit('\\').next().unwrap_or(path);
    let name = name.split(['{']).next().unwrap_or(name);
    let name = name.split("-S-1-5-").next().unwrap_or(name);
    if name.is_empty() { path } else { name }
}

/// The game programs Windows has recognised, and those with their own settings.
pub fn known_games() -> Result<Vec<String>> {
    use viro_core::resource::Hive::CurrentUser;
    const RECOGNISED: &str = r"System\GameConfigStore\Children";
    const CHOSEN: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";
    let mut programs = Vec::new();
    if let Some(games) = registry::open(CurrentUser, RECOGNISED)? {
        for game in games.keys().context("list the games")? {
            let key = format!(r"{RECOGNISED}\{game}");
            programs
                .extend(registry::text(CurrentUser, &key, "MatchedExeFullPath").unwrap_or(None));
        }
    }
    if let Some(chosen) = registry::open(CurrentUser, CHOSEN)? {
        let values = chosen.values().context("list the games")?;
        programs.extend(values.map(|(name, _)| name));
    }
    programs.retain(|program| viro_core::games::is_program(program));
    programs.sort_by_key(|program| program.to_lowercase());
    programs.dedup_by_key(|program| program.to_lowercase());
    Ok(programs)
}
