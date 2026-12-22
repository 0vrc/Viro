//! What VIRO does without its window. It cleans memory when someone presses the
//! shortcut, and by itself when the settings say so.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde::de::DeserializeOwned;
use viro_core::error::{Result, ViroError};
use viro_core::journal::now;
use viro_core::memory::{
    AREAS, AreaInfo, Emptied, MemoryClean, MemorySettings, MemoryUse, Schedule, Trigger,
};
use viro_windows::{hotkey::Hotkey, memory, shell};

use crate::backend::Backend;

const SETTINGS: &str = "memory.json";
const CLEANS: &str = "memory-cleans.json";
/// The list is also the log, so it covers a day of cleaning every 15 minutes.
const KEPT: usize = 100;
const TICK: Duration = Duration::from_secs(10);

pub struct Background {
    backend: Arc<Backend>,
    folder: PathBuf,
    notify: Box<dyn Fn(&str) + Send + Sync>,
    started: Instant,
    state: Mutex<State>,
    /// Wakes the schedule when the settings change.
    changed: Condvar,
    /// Another clean is refused until the running one ends.
    cleaning: AtomicBool,
    /// The page holds changes that are not applied yet.
    held: AtomicBool,
}

#[derive(Default)]
struct State {
    settings: MemorySettings,
    /// Newest first.
    cleans: Vec<MemoryClean>,
    /// Areas that this Windows does not know, with what it said.
    refused: Vec<Emptied>,
    schedule: Schedule,
    hotkey: Option<Hotkey>,
    shortcut_problem: Option<ViroError>,
    /// Goes up when the page has to read `MemoryView` again.
    revision: u32,
}

/// What the page reads every two seconds.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
pub struct MemoryNow {
    memory: MemoryUse,
    cleaning: bool,
    revision: u32,
}

/// Everything else the page shows.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MemoryView {
    areas: &'static [AreaInfo],
    settings: MemorySettings,
    /// Newest first.
    cleans: Vec<MemoryClean>,
    /// Areas that this Windows does not know. They switched themselves off.
    refused: Vec<Emptied>,
    /// Why the shortcut does not work.
    shortcut_problem: Option<ViroError>,
    /// Cleaning shows no Windows prompt now. Without this, nothing is cleaned
    /// on a schedule.
    allowed: bool,
}

impl Background {
    /// `notify` shows one sentence from VIRO's icon in the tray.
    pub fn start(
        backend: Arc<Backend>,
        folder: PathBuf,
        notify: impl Fn(&str) + Send + Sync + 'static,
    ) -> Arc<Self> {
        // Without the folder nothing is kept. Saving the settings then says so.
        let _ = std::fs::create_dir_all(&folder);
        let settings: MemorySettings = read(&folder.join(SETTINGS));
        let background = Arc::new(Self {
            state: Mutex::new(State {
                settings: settings.checked().unwrap_or_default(),
                cleans: read(&folder.join(CLEANS)),
                ..State::default()
            }),
            backend,
            folder,
            notify: Box::new(notify),
            started: Instant::now(),
            changed: Condvar::new(),
            cleaning: AtomicBool::new(false),
            held: AtomicBool::new(false),
        });
        background.register_shortcut(&mut background.state());
        let watched = Arc::clone(&background);
        thread::spawn(move || watched.watch());
        background
    }

    pub fn settings(&self) -> MemorySettings {
        self.state().settings.clone()
    }

    pub fn now(&self) -> Result<MemoryNow> {
        Ok(MemoryNow {
            memory: memory::read()?,
            cleaning: self.cleaning.load(Ordering::Acquire),
            revision: self.state().revision,
        })
    }

    pub fn view(&self) -> MemoryView {
        // While a clean runs, the backend cannot tell.
        let allowed = self.cleaning.load(Ordering::Acquire) || self.backend.may_empty_memory();
        let state = self.state();
        MemoryView {
            areas: AREAS,
            settings: state.settings.clone(),
            cleans: state.cleans.clone(),
            refused: state.refused.clone(),
            shortcut_problem: state.shortcut_problem.clone(),
            allowed,
        }
    }

    /// Asks for administrator access now, so the schedule never has to.
    pub fn allow(&self) -> Result<()> {
        self.backend.empty_memory(&[], true)?;
        self.state().revision += 1;
        Ok(())
    }

    pub fn change(self: &Arc<Self>, settings: MemorySettings) -> Result<()> {
        let settings = settings.checked()?;
        let mut state = self.state();
        // First, so an error means that nothing changed.
        save(&self.folder.join(SETTINGS), &settings)?;
        let old = std::mem::replace(&mut state.settings, settings);
        let every = |of: &MemorySettings| of.at_interval.then_some(of.interval);
        if every(&old) != every(&state.settings) {
            state.schedule.restart(self.started.elapsed());
        }
        let keys = |of: &MemorySettings| of.use_shortcut.then(|| of.shortcut.clone());
        if keys(&old) != keys(&state.settings) {
            self.register_shortcut(&mut state);
        }
        state.revision += 1;
        self.changed.notify_all();
        Ok(())
    }

    /// Cleans once. Whatever goes wrong with an area is part of the result.
    pub fn clean(&self, trigger: Trigger) -> Result<MemoryClean> {
        let _alone = Alone::enter(&self.cleaning)?;
        let areas = self.settings().areas_for(trigger);
        if areas.is_empty() {
            return Err(refused("Select what to clean first"));
        }
        let at = now();
        let before = memory::read()?;
        let answer = self.backend.empty_memory(&areas, !trigger.by_itself());
        let after = memory::read()?;

        let mut state = self.state();
        let areas = match answer {
            Ok(emptied) => {
                // Only then, because a file that could not be read may be fine.
                if state.switch_off_unknown(&emptied) {
                    let _ = save(&self.folder.join(SETTINGS), &state.settings);
                }
                emptied
            }
            // One reason stopped all of it.
            Err(problem) => areas
                .into_iter()
                .map(|area| Emptied {
                    area,
                    problem: Some(problem.clone()),
                })
                .collect(),
        };
        let clean = MemoryClean {
            at,
            trigger,
            before,
            after,
            areas,
        };
        state.cleans.insert(0, clean.clone());
        state.cleans.truncate(KEPT);
        state.schedule.cleaned(self.started.elapsed());
        state.revision += 1;
        // A list that cannot be saved is still there until VIRO closes.
        let _ = save(&self.folder.join(CLEANS), &state.cleans);
        // The page shows its own results.
        if state.settings.notify && trigger != Trigger::Button {
            drop(state);
            (self.notify)(&clean.summary());
        }
        Ok(clean)
    }

    /// For the tray and the shortcut, which cannot wait for the result.
    pub fn clean_soon(self: &Arc<Self>, trigger: Trigger) {
        let background = Arc::clone(self);
        thread::spawn(move || {
            if let Err(error) = background.clean(trigger)
                && background.settings().notify
            {
                (background.notify)(&format!("Memory was not cleaned. {error}."));
            }
        });
    }

    /// The page tells when it holds changes that are not applied yet.
    pub fn hold(&self, held: bool) {
        self.held.store(held, Ordering::Release);
    }

    /// Something would be lost if the page went away now.
    pub fn needs_page(&self) -> bool {
        self.held.load(Ordering::Acquire) || self.backend.is_busy()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Gives the old keys back and takes the new ones.
    fn register_shortcut(self: &Arc<Self>, state: &mut State) {
        state.hotkey = None;
        state.shortcut_problem = None;
        if !state.settings.use_shortcut {
            return;
        }
        // The keys belong to `self`, so a strong reference would keep both alive.
        let background = Arc::downgrade(self);
        let pressed = move || {
            if let Some(background) = background.upgrade() {
                background.clean_soon(Trigger::Shortcut);
            }
        };
        match Hotkey::register(&state.settings.shortcut, pressed) {
            Ok(hotkey) => state.hotkey = Some(hotkey),
            Err(problem) => state.shortcut_problem = Some(problem),
        }
    }

    fn watch(&self) {
        loop {
            let mut state = self.state();
            // Nothing to watch for, so this thread does not wake up at all.
            while !state.settings.cleans_by_itself() {
                state = self
                    .changed
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            let (mut state, _) = self
                .changed
                .wait_timeout(state, TICK)
                .unwrap_or_else(PoisonError::into_inner);
            let State {
                schedule, settings, ..
            } = &mut *state;
            let due = memory::read()
                .ok()
                .and_then(|now| schedule.due(settings, now.used_percent(), self.started.elapsed()));
            drop(state);
            // It would get in the way of a game, and of a change or a recording.
            if let Some(trigger) = due
                && !shell::is_full_screen()
                && !self.backend.is_busy()
                && self.backend.may_empty_memory()
            {
                // The list of cleans says what went wrong.
                let _ = self.clean(trigger);
            }
        }
    }
}

impl State {
    /// True when an area was switched off.
    fn switch_off_unknown(&mut self, emptied: &[Emptied]) -> bool {
        let selected = self.settings.areas.len();
        self.refused
            .retain(|old| emptied.iter().all(|new| new.area != old.area));
        for one in emptied {
            if let Some(ViroError::Unsupported { .. }) = one.problem {
                self.settings.areas.retain(|area| *area != one.area);
                self.refused.push(one.clone());
            }
        }
        self.settings.areas.len() < selected
    }
}

/// Holds the place of the one clean that may run.
struct Alone<'a>(&'a AtomicBool);

impl<'a> Alone<'a> {
    fn enter(cleaning: &'a AtomicBool) -> Result<Self> {
        if cleaning.swap(true, Ordering::AcqRel) {
            return Err(refused("VIRO is cleaning memory already"));
        }
        Ok(Self(cleaning))
    }
}

impl Drop for Alone<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn refused(reason: &str) -> ViroError {
    ViroError::Unsupported {
        reason: reason.into(),
    }
}

/// A file that is missing or damaged counts as empty.
fn read<T: DeserializeOwned + Default>(file: &Path) -> T {
    std::fs::read(file)
        .ok()
        .and_then(|text| serde_json::from_slice(&text).ok())
        .unwrap_or_default()
}

/// Writes a second file and swaps them, so a crash leaves the old one whole.
fn save(file: &Path, value: &impl Serialize) -> Result<()> {
    let new = file.with_extension("new");
    serde_json::to_vec(value)
        .map_err(std::io::Error::from)
        .and_then(|text| std::fs::write(&new, text))
        .and_then(|()| std::fs::rename(&new, file))
        .map_err(|error| refused(&format!("VIRO could not save its settings: {error}")))
}

#[cfg(test)]
mod tests {
    use viro_core::memory::Area;

    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let name = format!("viro-background-{}-{name}", std::process::id());
            Self(std::env::temp_dir().join(name))
        }

        fn start(&self) -> Arc<Background> {
            let backend = Arc::new(Backend::dry_run(&self.0));
            Background::start(backend, self.0.clone(), |_| {})
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn two_cleans_never_overlap() {
        let folder = Folder::new("overlap");
        let background = folder.start();
        let results: Vec<_> = thread::scope(|scope| {
            let cleans: Vec<_> = (0..4)
                .map(|_| scope.spawn(|| background.clean(Trigger::Button)))
                .collect();
            cleans.into_iter().map(|one| one.join().unwrap()).collect()
        });
        assert_eq!(results.iter().filter(|one| one.is_ok()).count(), 1);
        assert_eq!(background.view().cleans.len(), 1);
        assert!(background.clean(Trigger::Button).is_ok());
    }

    #[test]
    fn an_area_that_windows_refuses_switches_itself_off_and_says_why() {
        let folder = Folder::new("refused");
        let background = folder.start();
        let areas = vec![Area::WorkingSets, Area::RegistryCache];
        background
            .change(MemorySettings {
                areas: areas.clone(),
                ..MemorySettings::default()
            })
            .unwrap();
        let clean = background.clean(Trigger::Button).unwrap();
        assert_eq!(clean.areas.len(), 2);
        assert_eq!(clean.areas[0].problem, None);
        let page = background.view();
        assert_eq!(page.settings.areas, [Area::WorkingSets]);
        assert_eq!(page.refused, clean.areas[1..]);
    }

    #[test]
    fn settings_and_cleans_are_there_after_a_restart() {
        let folder = Folder::new("restart");
        let settings = MemorySettings {
            limit: 70,
            close_to_tray: true,
            ..MemorySettings::default()
        };
        {
            let background = folder.start();
            background.change(settings.clone()).unwrap();
            background.clean(Trigger::Tray).unwrap();
        }
        let page = folder.start().view();
        assert_eq!(page.settings, settings);
        assert_eq!(page.cleans[0].trigger, Trigger::Tray);

        std::fs::write(folder.0.join(SETTINGS), "{ broken").unwrap();
        let background = folder.start();
        assert_eq!(background.settings(), MemorySettings::default());
        // Nobody chose the defaults, so a clean does not write them over the file.
        background.clean(Trigger::Button).unwrap();
        assert_eq!(
            std::fs::read_to_string(folder.0.join(SETTINGS)).unwrap(),
            "{ broken"
        );
    }

    #[test]
    fn settings_that_cannot_be_saved_are_not_used() {
        let folder = Folder::new("unsaved");
        let background = folder.start();
        std::fs::create_dir(folder.0.join(SETTINGS)).unwrap();
        let settings = MemorySettings {
            limit: 70,
            ..MemorySettings::default()
        };
        assert!(background.change(settings).is_err());
        assert_eq!(background.settings(), MemorySettings::default());
    }

    #[test]
    fn nothing_selected_is_an_error_and_not_a_clean() {
        let folder = Folder::new("nothing");
        let background = folder.start();
        let settings = MemorySettings {
            areas: vec![Area::StandbyList],
            ..MemorySettings::default()
        };
        background.change(settings).unwrap();
        // It can freeze the PC, so the schedule leaves it out.
        assert!(background.clean(Trigger::Interval).is_err());
        assert!(background.view().cleans.is_empty());
        assert!(background.clean(Trigger::Button).is_ok());
    }
}
