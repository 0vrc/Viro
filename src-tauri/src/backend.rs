//! What the interface can ask for. Commands only pass calls on to this.

#[cfg(debug_assertions)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use serde::Serialize;
use viro_core::engine::Engine;
use viro_core::error::{Result, ViroError};
use viro_core::facts::Facts;
use viro_core::games::{self, Game, GameSetting, GameState};
use viro_core::jobs::{Cleaned, Found, Jobs, Place, Tool, ToolResult};
use viro_core::journal::{Action, Change, Journal, Outcome, held};
use viro_core::measure::Capture;
use viro_core::memory::{Area, Emptied};
use viro_core::own::{Own, OwnEntry};
use viro_core::plan::{self, Approved, Histories, Intent, Line, Review};
use viro_core::protocol::{Request, Response, RestorePoint};
use viro_core::resource::{Scope, System};
use viro_core::startup::StartupEntry;
use viro_core::state::{TweakState, states};
use viro_core::usage::{Snapshot, Usage, usage};
use viro_windows::facts::{facts, started};
use viro_windows::jobs::WindowsJobs;
use viro_windows::settings::{Windows, announce};
use viro_windows::{apps, capture, elevation::is_elevated, memory, startup, storage};
use viro_worker::{MemoryClient, Service, WorkerClient};

use crate::commands::machine::RecordingStage;
#[cfg(debug_assertions)]
use crate::sandbox::{self, DryJobs, Sandbox};

type AnySystem = Box<dyn System + Send + Sync>;
type AnyJobs = Box<dyn Jobs + Send>;

pub struct Backend {
    on: On,
    system: AnySystem,
    facts: OnceLock<Facts>,
    /// Opened on first use. Holds this user's history for as long as VIRO runs.
    user: Mutex<Option<Engine<AnySystem>>>,
    /// `None` until a change first needs administrator access.
    machine: Mutex<Option<Machine>>,
    /// Work for the current user that needs no administrator access.
    jobs: Mutex<AnyJobs>,
    /// `None` until someone first cleans memory without VIRO's scheduled task.
    cleaner: Mutex<Option<Cleaner>>,
    /// Held from the countdown of a recording to its end.
    recording: Mutex<()>,
    /// The last reading of the running programs.
    snapshot: Mutex<Option<Snapshot>>,
    user_history: PathBuf,
    machine_history: PathBuf,
}

/// What changes are made to.
enum On {
    ThisPc,
    #[cfg(debug_assertions)]
    DryRun(Sandbox),
}

/// Whatever carries out changes that need administrator access.
enum Machine {
    Worker(WorkerClient),
    /// This process is already elevated, or nothing real is changed.
    Here(Box<Service<AnySystem, AnyJobs>>),
}

/// Whatever cleans memory. It stays apart from `Machine`, so what is left running
/// between two cleans can do nothing else.
enum Cleaner {
    Process(MemoryClient),
    /// This process is already elevated, or nothing real is cleaned.
    Here(fn(&[Area]) -> Vec<Emptied>),
}

impl On {
    fn system(&self) -> AnySystem {
        match self {
            Self::ThisPc => Box::new(Windows),
            #[cfg(debug_assertions)]
            Self::DryRun(sandbox) => Box::new(sandbox.clone()),
        }
    }

    fn jobs(&self) -> AnyJobs {
        match self {
            Self::ThisPc => Box::new(WindowsJobs::default()),
            #[cfg(debug_assertions)]
            Self::DryRun(_) => Box::new(DryJobs::default()),
        }
    }
}

impl Machine {
    fn call(&mut self, request: &Request) -> Result<Response> {
        match self {
            Self::Worker(client) => client.call(request),
            Self::Here(service) => Ok(service.answer(request)),
        }
    }
}

impl Cleaner {
    fn empty(&mut self, areas: &[Area]) -> Result<Vec<Emptied>> {
        match self {
            Self::Process(client) => client.empty(areas),
            Self::Here(empty) => Ok(empty(areas)),
        }
    }
}

/// How one approved change ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
#[serde(tag = "kind", content = "detail", rename_all = "camelCase")]
pub enum Applied {
    Finished(Outcome),
    Failed(ViroError),
}

/// One line of the history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    /// Milliseconds since 1970, UTC.
    #[cfg_attr(test, ts(type = "number"))]
    pub at: u64,
    pub administrator: bool,
    pub action: Action,
    pub subject: String,
    pub title: String,
    pub choice: String,
    /// `None` when VIRO stopped part-way and has not repaired it yet.
    pub outcome: Option<Outcome>,
    pub lines: Vec<Line>,
    /// VIRO still holds a change to this subject, so it can be undone.
    pub undoable: bool,
}

impl Backend {
    pub fn new() -> Result<Self> {
        #[cfg(debug_assertions)]
        if std::env::var_os(sandbox::VARIABLE).is_some_and(|value| value == "1") {
            let name = format!("viro-dry-run-{}", std::process::id());
            return Ok(Self::dry_run(&std::env::temp_dir().join(name)));
        }
        Ok(Self::on(
            On::ThisPc,
            storage::user_history()?,
            storage::machine_history()?,
        ))
    }

    #[cfg(debug_assertions)]
    pub fn dry_run(folder: &Path) -> Self {
        let _ = std::fs::create_dir_all(folder);
        Self::on(
            On::DryRun(Sandbox::default()),
            folder.join("user.jsonl"),
            folder.join("machine.jsonl"),
        )
    }

    fn on(on: On, user_history: PathBuf, machine_history: PathBuf) -> Self {
        Self {
            system: on.system(),
            jobs: Mutex::new(on.jobs()),
            cleaner: Mutex::new(None),
            recording: Mutex::new(()),
            snapshot: Mutex::default(),
            on,
            facts: OnceLock::new(),
            user: Mutex::new(None),
            machine: Mutex::new(None),
            user_history,
            machine_history,
        }
    }

    pub fn is_dry_run(&self) -> bool {
        !matches!(self.on, On::ThisPc)
    }

    pub fn facts(&self) -> &Facts {
        self.facts.get_or_init(facts)
    }

    pub fn states(&self) -> Result<Vec<TweakState>> {
        self.with_histories(|histories| states(&self.system, self.facts(), started(), histories))
    }

    pub fn review(&self, intents: Vec<Intent>) -> Result<Vec<Review>> {
        self.with_histories(|histories| {
            plan::review(intents, &self.system, self.facts(), histories)
        })
    }

    /// Carries out approved changes in order and reports each one as it ends.
    pub fn apply(
        &self,
        approved: &[(Scope, Approved)],
        mut report: impl FnMut(usize, Applied),
    ) -> Result<()> {
        let mut declined = false;
        let mut touched_user = false;
        for (index, (scope, approved)) in approved.iter().enumerate() {
            let result = match scope {
                Scope::User => {
                    touched_user = true;
                    self.user().and_then(|mut engine| {
                        let engine = engine.as_mut().ok_or(ViroError::ChangedSinceReview)?;
                        plan::apply(engine, Scope::User, self.facts(), approved)
                    })
                }
                // One "No" covers every change that needs the same permission.
                Scope::Machine if declined => Err(ViroError::ElevationDeclined),
                Scope::Machine => match self.machine_call(&Request::Apply(approved.clone())) {
                    Ok(Response::Applied(outcome)) => Ok(outcome),
                    Ok(_) => Err(unexpected_answer()),
                    Err(error) => Err(error),
                },
            };
            declined |= result == Err(ViroError::ElevationDeclined);
            report(
                index,
                result.map_or_else(Applied::Failed, Applied::Finished),
            );
        }
        if touched_user && !self.is_dry_run() {
            announce();
        }
        Ok(())
    }

    pub fn create_restore_point(&self) -> Result<RestorePoint> {
        match self.machine_call(&Request::CreateRestorePoint)? {
            Response::RestorePoint(result) => Ok(result),
            _ => Err(unexpected_answer()),
        }
    }

    pub fn usage(&self) -> Result<Usage> {
        let now = viro_windows::usage::snapshot()?;
        let mut before = self.snapshot.lock().unwrap_or_else(PoisonError::into_inner);
        let usage = usage(before.as_ref(), &now);
        *before = Some(now);
        Ok(usage)
    }

    pub fn run_tool(&self, tool: Tool) -> Result<ToolResult> {
        if !tool.info().administrator {
            return self.jobs().run_tool(tool);
        }
        match self.machine_call(&Request::Run(tool))? {
            Response::Ran(result) => Ok(result),
            _ => Err(unexpected_answer()),
        }
    }

    pub fn scan(&self, places: &[Place]) -> Result<Vec<Found>> {
        let (user, machine) = split(places);
        let mut found = self.jobs().scan(&user)?;
        if !machine.is_empty() {
            match self.machine_call(&Request::Scan(machine))? {
                Response::Found(more) => found.extend(more),
                _ => return Err(unexpected_answer()),
            }
        }
        Ok(found)
    }

    pub fn clean(&self, places: &[Place]) -> Result<Vec<Cleaned>> {
        let (user, machine) = split(places);
        let mut cleaned = self.jobs().clean(&user)?;
        if !machine.is_empty() {
            match self.machine_call(&Request::Clean(machine))? {
                Response::Cleaned(more) => cleaned.extend(more),
                _ => return Err(unexpected_answer()),
            }
        }
        Ok(cleaned)
    }

    /// Without VIRO's scheduled task this needs the Windows prompt once, for as
    /// long as VIRO runs. `ask` allows it.
    pub fn empty_memory(&self, areas: &[Area], ask: bool) -> Result<Vec<Emptied>> {
        if self.has_memory_task() {
            return self.start_task()?.empty(areas);
        }
        let mut cleaner = self.cleaner.lock().unwrap_or_else(PoisonError::into_inner);
        // The process may have ended since the last time. An empty list shows it.
        let alive = cleaner
            .as_mut()
            .is_some_and(|cleaner| cleaner.empty(&[]).is_ok());
        if !alive {
            *cleaner = None;
            if !ask && self.needs_prompt() {
                return Err(ViroError::Unsupported {
                    reason: "VIRO has no permission to clean memory now".into(),
                });
            }
            *cleaner = Some(self.start_cleaner()?);
        }
        cleaner.as_mut().ok_or_else(unexpected_answer)?.empty(areas)
    }

    /// The next clean shows no Windows prompt. While one is open, this is false.
    pub fn may_empty_memory(&self) -> bool {
        !self.needs_prompt()
            || self
                .cleaner
                .try_lock()
                .is_ok_and(|cleaner| cleaner.is_some())
            || self.has_memory_task()
    }

    fn has_memory_task(&self) -> bool {
        Own::MemoryTask.is_on(&self.system) == Ok(true)
    }

    /// A dry run says yes, so the interface can show what happens without
    /// permission. No prompt appears there.
    fn needs_prompt(&self) -> bool {
        self.is_dry_run() || !is_elevated().unwrap_or(false)
    }

    fn start_task(&self) -> Result<Cleaner> {
        match self.on {
            On::ThisPc => MemoryClient::start_task().map(Cleaner::Process),
            #[cfg(debug_assertions)]
            On::DryRun(_) => Ok(Cleaner::Here(sandbox::empty)),
        }
    }

    fn start_cleaner(&self) -> Result<Cleaner> {
        match self.on {
            On::ThisPc if is_elevated()? => Ok(Cleaner::Here(memory::empty)),
            On::ThisPc => MemoryClient::launch().map(Cleaner::Process),
            #[cfg(debug_assertions)]
            On::DryRun(_) => Ok(Cleaner::Here(sandbox::empty)),
        }
    }

    /// A change, a scan, a recording or a job for administrators is running.
    pub fn is_busy(&self) -> bool {
        self.user.try_lock().is_err()
            || self.jobs.try_lock().is_err()
            || self.machine.try_lock().is_err()
            || self.recording.try_lock().is_err()
    }

    pub fn own_entries(&self) -> Result<Vec<OwnEntry>> {
        let held = self.held_subjects()?;
        Ok(Own::ALL
            .map(|entry| entry.entry(&self.system, held.contains(entry.subject())))
            .into())
    }

    pub fn remove_app(&self, family: &str) -> Result<()> {
        match self.on {
            On::ThisPc => apps::remove(family),
            #[cfg(debug_assertions)]
            On::DryRun(_) => sandbox::refuse(),
        }
    }

    pub fn startup(&self) -> Result<Vec<StartupEntry>> {
        let held = self.held_subjects()?;
        startup::entries(&self.system, |subject| held.contains(subject))
    }

    pub fn games(&self, added: Vec<String>) -> Result<Vec<Game>> {
        let held = self.held_subjects()?;
        let mut programs = startup::known_games()?;
        for program in added {
            let is_new = !programs
                .iter()
                .any(|known| known.eq_ignore_ascii_case(&program));
            if is_new && games::is_program(&program) {
                programs.push(program);
            }
        }
        let mut list = Vec::new();
        for program in programs {
            let mut settings = Vec::new();
            for setting in GameSetting::ALL {
                let subject = setting.subject(&program);
                settings.push(GameState {
                    setting,
                    choice: setting.current(&program, &self.system)?,
                    changed: held.contains(&subject),
                    subject,
                });
            }
            list.push(Game {
                name: games::name(&program).to_owned(),
                installed: std::path::Path::new(&program).is_file(),
                program,
                settings,
            });
        }
        // A game that is gone matters only while VIRO holds a change to it.
        list.retain(|game| game.installed || game.settings.iter().any(|state| state.changed));
        list.sort_by_key(|game| game.name.to_lowercase());
        Ok(list)
    }

    /// Waits, so the person can switch to the game, then records.
    pub fn record_frames(
        &self,
        delay: u32,
        seconds: u32,
        stage: impl Fn(RecordingStage),
    ) -> Result<Vec<Capture>> {
        let _recording = self
            .recording
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        // The permission prompt would otherwise appear over the game.
        self.machine_call(&Request::Status)?;
        stage(RecordingStage::Waiting);
        std::thread::sleep(Duration::from_secs(delay.min(60).into()));
        capture::beep();
        stage(RecordingStage::Recording);
        let answer = self.machine_call(&Request::Capture { seconds });
        capture::beep();
        match answer? {
            Response::Captured(captures) => Ok(captures),
            _ => Err(unexpected_answer()),
        }
    }

    fn jobs(&self) -> MutexGuard<'_, AnyJobs> {
        self.jobs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Everything VIRO has changed and not yet undone.
    fn held_subjects(&self) -> Result<std::collections::HashSet<String>> {
        self.with_histories(|histories| {
            [histories.user, histories.machine]
                .into_iter()
                .flat_map(|changes| held(changes).into_values().map(|held| held.subject))
                .collect()
        })
    }

    /// Starts the administrator process, which repairs an interrupted change.
    pub fn repair(&self) -> Result<()> {
        self.machine_call(&Request::Status).map(|_| ())
    }

    /// Every change, newest first.
    pub fn history(&self) -> Result<Vec<Entry>> {
        self.with_histories(|histories| {
            let mut entries = entries(histories.user, false);
            entries.extend(self::entries(histories.machine, true));
            entries.sort_by_key(|entry| std::cmp::Reverse(entry.at));
            entries
        })
    }

    /// Undoes everything, for `viro.exe restore --all`. Returns the titles of
    /// changes that could not be undone.
    pub fn restore_all(&self) -> Result<(usize, Vec<String>)> {
        let mut subjects: Vec<String> = self.held_subjects()?.into_iter().collect();
        subjects.sort();
        let intents = subjects
            .into_iter()
            .map(|subject| Intent::Undo { subject })
            .collect();
        let reviews = self.review(intents)?;
        let (ready, blocked): (Vec<Review>, Vec<Review>) = reviews
            .into_iter()
            .partition(|review| review.problem.is_none());
        let approved: Vec<(Scope, Approved)> = ready
            .iter()
            .map(|review| {
                let scope = if review.administrator {
                    Scope::Machine
                } else {
                    Scope::User
                };
                let approved = Approved {
                    intent: review.intent.clone(),
                    fingerprint: review.fingerprint.clone(),
                };
                (scope, approved)
            })
            .collect();
        let mut left: Vec<String> = blocked.into_iter().map(|review| review.title).collect();
        self.apply(&approved, |index, applied| {
            if applied != Applied::Finished(Outcome::Verified) {
                left.push(ready[index].title.clone());
            }
        })?;
        Ok((ready.len(), left))
    }

    fn with_histories<T>(&self, read: impl FnOnce(Histories) -> T) -> Result<T> {
        let machine = Journal::read(&self.machine_history)?;
        let user = self.user()?;
        Ok(read(Histories {
            user: user.as_ref().map_or(&[], Engine::changes),
            machine: &machine,
        }))
    }

    /// This user's engine. Opening it repairs an interrupted change.
    fn user(&self) -> Result<MutexGuard<'_, Option<Engine<AnySystem>>>> {
        let mut user = self.user.lock().unwrap_or_else(PoisonError::into_inner);
        if user.is_none() {
            let journal = Journal::open(&self.user_history)?;
            *user = Some(Engine::open(self.on.system(), journal)?);
        }
        Ok(user)
    }

    fn start_machine(&self) -> Result<Machine> {
        match &self.on {
            On::ThisPc if is_elevated()? => viro_worker::service(self.on.system(), self.on.jobs())
                .map(|service| Machine::Here(service.into())),
            On::ThisPc => WorkerClient::launch().map(Machine::Worker),
            #[cfg(debug_assertions)]
            On::DryRun(_) => {
                let journal = Journal::open(&self.machine_history)?;
                let engine = Engine::open(self.on.system(), journal)?;
                let service = Service::new(engine, self.facts().clone(), self.on.jobs());
                Ok(Machine::Here(Box::new(service)))
            }
        }
    }

    fn machine_call(&self, request: &Request) -> Result<Response> {
        let mut machine = self.machine.lock().unwrap_or_else(PoisonError::into_inner);
        // A worker that timed out leaves a dead connection behind. Asking for its
        // status first means a change is never sent twice.
        let alive = machine
            .as_mut()
            .is_some_and(|machine| machine.call(&Request::Status).is_ok());
        if !alive {
            *machine = None;
            *machine = Some(self.start_machine()?);
        }
        let answer = machine
            .as_mut()
            .ok_or_else(unexpected_answer)?
            .call(request)?;
        match answer {
            Response::Failed(error) => Err(error),
            answer => Ok(answer),
        }
    }
}

fn entries(changes: &[Change], administrator: bool) -> Vec<Entry> {
    let held = held(changes);
    changes
        .iter()
        .map(|change| Entry {
            id: format!("{}{}", if administrator { "pc" } else { "user" }, change.id),
            at: change.at,
            administrator,
            action: change.action,
            subject: change.subject.clone(),
            title: change.title.clone(),
            choice: change.choice.clone(),
            outcome: change.outcome.clone(),
            lines: change.steps.iter().map(Line::from).collect(),
            undoable: held.values().any(|held| held.subject == change.subject),
        })
        .collect()
}

/// Places of the current user, then places of the whole PC.
fn split(places: &[Place]) -> (Vec<Place>, Vec<Place>) {
    places
        .iter()
        .partition(|place| place.scope() == Scope::User)
}

fn unexpected_answer() -> ViroError {
    ViroError::WorkerUnavailable {
        reason: "it gave an unexpected answer".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn dry_run(name: &str) -> (Backend, Folder) {
        let name = format!("viro-backend-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        (Backend::dry_run(&folder), Folder(folder))
    }

    /// The first choice that differs from what this PC has now.
    fn a_change(backend: &Backend, administrator: bool) -> Review {
        for tweak in viro_core::catalog::tweaks() {
            for choice in tweak.choices {
                let intent = Intent::Set {
                    tweak: tweak.id.into(),
                    choice: choice.id.into(),
                };
                let review = backend.review(vec![intent]).unwrap().remove(0);
                if review.administrator == administrator && !review.lines.is_empty() {
                    return review;
                }
            }
        }
        panic!("nothing on this PC can change");
    }

    fn apply(backend: &Backend, review: &Review) -> Applied {
        let scope = if review.administrator {
            Scope::Machine
        } else {
            Scope::User
        };
        let approved = Approved {
            intent: review.intent.clone(),
            fingerprint: review.fingerprint.clone(),
        };
        let mut result = None;
        backend
            .apply(&[(scope, approved)], |_, applied| result = Some(applied))
            .unwrap();
        result.unwrap()
    }

    #[test]
    fn a_change_is_applied_recorded_and_undone_for_both_kinds() {
        let (backend, _folder) = dry_run("both");
        for administrator in [false, true] {
            let before = backend.states().unwrap();
            let review = a_change(&backend, administrator);
            assert_eq!(
                apply(&backend, &review),
                Applied::Finished(Outcome::Verified)
            );

            let newest = backend.history().unwrap().remove(0);
            assert_eq!(newest.lines, review.lines);
            assert_eq!(newest.administrator, administrator);
            assert!(newest.undoable);

            let subject = review.intent.subject().to_owned();
            let changed = backend.states().unwrap();
            assert!(
                changed
                    .iter()
                    .any(|state| state.id == subject && state.changed.is_some())
            );

            assert_eq!(
                apply(&backend, &review),
                Applied::Failed(ViroError::ChangedSinceReview)
            );

            let undo = backend
                .review(vec![Intent::Undo { subject }])
                .unwrap()
                .remove(0);
            assert_eq!(undo.administrator, administrator);
            assert_eq!(apply(&backend, &undo), Applied::Finished(Outcome::Verified));
            let after = backend.states().unwrap();
            let settings = |states: &[TweakState]| -> Vec<_> {
                states.iter().map(|state| state.settings.clone()).collect()
            };
            assert_eq!(settings(&after), settings(&before));
        }
    }

    #[test]
    fn startup_items_and_games_can_be_changed_and_undone() {
        let (backend, _folder) = dry_run("items");
        let program = r"C:\Windows\explorer.exe";
        let games = || backend.games(vec![program.into()]).unwrap();
        let choice = || {
            let games = games();
            let game = games.iter().find(|game| game.program == program).unwrap();
            (game.settings[0].choice, game.settings[0].changed)
        };
        assert_eq!(choice(), (Some("windows"), false));
        let intent = Intent::Game {
            program: program.into(),
            setting: GameSetting::Graphics,
            choice: "performance".into(),
        };
        let review = backend.review(vec![intent]).unwrap().remove(0);
        assert_eq!(
            apply(&backend, &review),
            Applied::Finished(Outcome::Verified)
        );
        assert_eq!(choice(), (Some("performance"), true));

        // Every startup item on this PC can be reviewed and switched.
        let before = backend.startup().unwrap();
        let intents = before.iter().map(|entry| Intent::Startup {
            item: entry.item.clone(),
            enabled: !entry.enabled,
        });
        for review in backend.review(intents.collect()).unwrap() {
            assert_eq!(
                apply(&backend, &review),
                Applied::Finished(Outcome::Verified)
            );
        }
        for (before, after) in before.iter().zip(backend.startup().unwrap()) {
            assert_eq!(before.subject, after.subject);
            assert!(after.changed && after.enabled != before.enabled);
        }
        assert_eq!(backend.restore_all().unwrap().1, Vec::<String>::new());
        assert_eq!(choice(), (Some("windows"), false));
    }

    #[test]
    fn viros_own_entries_are_switched_reviewed_and_undone() {
        let (backend, _folder) = dry_run("own");
        for entry in Own::ALL {
            let state = || {
                let entries = backend.own_entries().unwrap();
                let one = entries.into_iter().find(|one| one.entry == entry).unwrap();
                assert_eq!(one.problem, None);
                (one.enabled, one.changed)
            };
            assert_eq!(state(), (false, false));
            let intent = Intent::Own {
                entry,
                enabled: true,
            };
            let review = backend.review(vec![intent]).unwrap().remove(0);
            assert_eq!(
                apply(&backend, &review),
                Applied::Finished(Outcome::Verified)
            );
            assert_eq!(state(), (true, true));
        }
        assert_eq!(backend.restore_all().unwrap(), (2, Vec::new()));
        assert!(
            backend
                .own_entries()
                .unwrap()
                .iter()
                .all(|one| !one.enabled && !one.changed)
        );
    }

    #[test]
    fn memory_is_cleaned_without_a_prompt_only_after_one_or_with_the_task() {
        let areas = [Area::WorkingSets];
        let (backend, _folder) = dry_run("asked");
        assert!(!backend.may_empty_memory());
        assert!(backend.empty_memory(&areas, false).is_err());
        assert_eq!(backend.empty_memory(&areas, true).unwrap().len(), 1);
        assert!(backend.may_empty_memory());
        assert_eq!(backend.empty_memory(&areas, false).unwrap().len(), 1);

        let (backend, _folder) = dry_run("task");
        let intent = Intent::Own {
            entry: Own::MemoryTask,
            enabled: true,
        };
        let review = backend.review(vec![intent]).unwrap().remove(0);
        apply(&backend, &review);
        assert!(backend.may_empty_memory());
        assert_eq!(backend.empty_memory(&areas, false).unwrap().len(), 1);
    }

    #[test]
    fn a_dry_run_looks_for_files_and_removes_none() {
        let (backend, _folder) = dry_run("files");
        let places = [Place::CrashReports, Place::WindowsTemp];
        assert_eq!(backend.scan(&places).unwrap().len(), 2);
        assert!(backend.clean(&places).is_err());
        assert!(backend.run_tool(Tool::RestartExplorer).is_err());
        assert!(
            backend
                .remove_app("Microsoft.BingWeather_8wekyb3d8bbwe")
                .is_err()
        );
    }

    #[test]
    fn restore_all_undoes_everything_once() {
        let (backend, _folder) = dry_run("all");
        for administrator in [false, true] {
            let review = a_change(&backend, administrator);
            apply(&backend, &review);
        }
        assert_eq!(backend.restore_all().unwrap(), (2, Vec::new()));
        assert_eq!(backend.restore_all().unwrap(), (0, Vec::new()));
        assert!(
            backend
                .history()
                .unwrap()
                .iter()
                .all(|entry| !entry.undoable)
        );
    }

    #[test]
    fn a_change_sent_to_the_wrong_process_is_refused() {
        let (backend, _folder) = dry_run("wrong");
        let review = a_change(&backend, true);
        let wrong = Review {
            administrator: false,
            ..review
        };
        assert!(matches!(apply(&backend, &wrong), Applied::Failed(_)));
        assert!(backend.history().unwrap().is_empty());
    }
}
