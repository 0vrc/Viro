//! What the interface can ask for. Commands only pass calls on to this.

#[cfg(debug_assertions)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use serde::Serialize;
use viro_core::engine::Engine;
use viro_core::error::{Result, ViroError};
use viro_core::facts::Facts;
use viro_core::journal::{Action, Change, Journal, Outcome, held};
use viro_core::plan::{self, Approved, Histories, Intent, Line, Review};
use viro_core::protocol::{Request, Response, RestorePoint};
use viro_core::resource::{Scope, System};
use viro_core::state::{TweakState, states};
use viro_windows::facts::{facts, started};
use viro_windows::settings::{Windows, announce};
use viro_windows::{elevation::is_elevated, storage};
use viro_worker::{Service, WorkerClient};

#[cfg(debug_assertions)]
use crate::sandbox::{self, Sandbox};

type AnySystem = Box<dyn System + Send + Sync>;

pub struct Backend {
    on: On,
    system: AnySystem,
    facts: OnceLock<Facts>,
    /// Opened on first use. Holds this user's history for as long as VIRO runs.
    user: Mutex<Option<Engine<AnySystem>>>,
    /// `None` until a change first needs administrator access.
    machine: Mutex<Option<Machine>>,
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
    Here(Box<Service<AnySystem>>),
}

impl On {
    fn system(&self) -> AnySystem {
        match self {
            Self::ThisPc => Box::new(Windows),
            #[cfg(debug_assertions)]
            Self::DryRun(sandbox) => Box::new(sandbox.clone()),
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
        let intents = self.with_histories(|histories| {
            let mut subjects: Vec<String> = [histories.user, histories.machine]
                .into_iter()
                .flat_map(|changes| held(changes).into_values().map(|held| held.subject))
                .collect();
            subjects.sort();
            subjects.dedup();
            subjects
                .into_iter()
                .map(|subject| Intent::Undo { subject })
                .collect::<Vec<_>>()
        })?;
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
            On::ThisPc if is_elevated()? => {
                viro_worker::service(self.on.system()).map(|service| Machine::Here(service.into()))
            }
            On::ThisPc => WorkerClient::launch().map(Machine::Worker),
            #[cfg(debug_assertions)]
            On::DryRun(_) => {
                let journal = Journal::open(&self.machine_history)?;
                let engine = Engine::open(self.on.system(), journal)?;
                let service = Service::new(engine, self.facts().clone(), || {
                    Err(ViroError::Unsupported {
                        reason: "A dry run makes no restore point".into(),
                    })
                });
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
