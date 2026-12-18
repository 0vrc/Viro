//! Applies and undoes changes so that a crash at any moment can be repaired.

use crate::error::{Result, ViroError};
use crate::journal::{Action, Change, Event, Journal, Outcome, Step, held};
use crate::resource::{Reading, Resource, System, Target, Value};

/// A change that is ready to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Work {
    pub action: Action,
    pub subject: String,
    pub title: String,
    pub choice: String,
    pub steps: Vec<Step>,
}

pub struct Engine<S> {
    system: S,
    journal: Journal,
}

impl<S: System> Engine<S> {
    /// Takes over a history file and repairs anything a crash left half-done.
    pub fn open(system: S, journal: Journal) -> Result<Self> {
        let mut engine = Self { system, journal };
        engine.recover()?;
        Ok(engine)
    }

    pub fn system(&self) -> &S {
        &self.system
    }

    pub fn changes(&self) -> &[Change] {
        self.journal.changes()
    }

    /// Runs one change. An error means Windows was never touched. After that
    /// point every result, good or bad, is an outcome in the history.
    pub fn run(&mut self, work: Work) -> Result<Outcome> {
        if work.steps.is_empty() {
            return Ok(Outcome::Verified);
        }
        for step in &work.steps {
            if !read(&self.system, &step.resource)?.matches(&step.before) {
                return Err(ViroError::ChangedSinceReview);
            }
        }
        let steps = work.steps.clone();
        let change = self.journal.append(Event::Started {
            action: work.action,
            subject: work.subject,
            title: work.title,
            choice: work.choice,
            steps: work.steps,
        })?;

        let failure = steps.iter().find_map(|step| {
            self.system
                .write(&step.resource, &step.after)
                .and_then(|()| verify(&self.system, &step.resource, &step.after))
                .err()
        });
        let outcome = match failure {
            None => Outcome::Verified,
            Some(error) => put_back(&self.system, &steps, error.to_string()),
        };
        self.journal.append(Event::Finished {
            change,
            outcome: outcome.clone(),
        })?;
        Ok(outcome)
    }

    fn recover(&mut self) -> Result<()> {
        let unfinished: Vec<(u64, Vec<Step>)> = self
            .journal
            .changes()
            .iter()
            .filter(|change| change.outcome.is_none())
            .map(|change| (change.id, change.steps.clone()))
            .collect();
        for (change, steps) in unfinished {
            let outcome = put_back(
                &self.system,
                &steps,
                "VIRO stopped before it finished".into(),
            );
            self.journal.append(Event::Finished { change, outcome })?;
        }
        Ok(())
    }
}

/// Returns each setting to its value before the change. A setting that holds
/// neither the old nor the new value was changed by something else. It is left
/// alone and reported.
fn put_back(system: &impl System, steps: &[Step], reason: String) -> Outcome {
    let mut left = Vec::new();
    for step in steps.iter().rev() {
        let restored = read(system, &step.resource).and_then(|current| {
            if current == step.before {
                return Ok(());
            }
            if !current.matches(&step.after) && !current.matches(&step.before) {
                return Err(ViroError::ChangedSinceReview);
            }
            system.write(&step.resource, &step.before)?;
            verify(system, &step.resource, &step.before)
        });
        if let Err(error) = restored {
            left.push(format!("{} ({error})", step.resource));
        }
    }
    if left.is_empty() {
        Outcome::RolledBack { reason }
    } else {
        Outcome::Incomplete { reason, left }
    }
}

fn read(system: &impl System, resource: &Resource) -> Result<Value> {
    match system.read(resource)? {
        Reading::Value(value) => Ok(value),
        Reading::Unavailable(reason) => Err(ViroError::Unsupported { reason }),
    }
}

fn verify(system: &impl System, resource: &Resource, expected: &Value) -> Result<()> {
    if read(system, resource)?.matches(expected) {
        Ok(())
    } else {
        Err(ViroError::VerifyFailed {
            location: resource.to_string(),
        })
    }
}

/// The steps that would move this PC to the targets. Settings that already
/// match are left out.
pub fn steps_to(system: &impl System, targets: &[Target]) -> Result<Vec<Step>> {
    let mut steps = Vec::new();
    for target in targets {
        let target = system.resolve(target)?;
        let before = read(system, &target.resource)?;
        if !target.accepts(&before) {
            steps.push(Step {
                resource: target.resource,
                before,
                after: target.value,
            });
        }
    }
    Ok(steps)
}

/// The steps that would return everything a subject changed to its value before
/// VIRO.
pub fn steps_to_undo(system: &impl System, changes: &[Change], subject: &str) -> Result<Vec<Step>> {
    let mut steps = Vec::new();
    for (resource, held) in held(changes) {
        if held.subject != subject {
            continue;
        }
        steps.push(Step {
            before: read(system, &resource)?,
            after: held.original,
            resource,
        });
    }
    steps.sort_by_key(|step| step.resource.to_string());
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::PathBuf;

    use super::*;
    use crate::fake::{Crash, Fake};
    use crate::resource::Hive;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("viro-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn history(&self) -> PathBuf {
            self.0.join("history.jsonl")
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn setting(name: &'static str) -> Resource {
        Resource::Registry {
            hive: Hive::CurrentUser,
            key: "Software".into(),
            name: name.into(),
        }
    }

    fn target(name: &'static str, value: u32) -> Target {
        Target {
            resource: setting(name),
            value: Value::Number(value),
            also: &[],
        }
    }

    fn engine(fake: &Fake, dir: &TempDir) -> Engine<Fake> {
        Engine::open(fake.clone(), Journal::open(&dir.history()).unwrap()).unwrap()
    }

    fn set(engine: &mut Engine<Fake>, subject: &str, targets: &[Target]) -> Result<Outcome> {
        let steps = steps_to(engine.system(), targets)?;
        engine.run(work(Action::Set, subject, steps))
    }

    fn undo(engine: &mut Engine<Fake>, subject: &str) -> Result<Outcome> {
        let steps = steps_to_undo(engine.system(), engine.changes(), subject)?;
        engine.run(work(Action::Undo, subject, steps))
    }

    fn work(action: Action, subject: &str, steps: Vec<Step>) -> Work {
        Work {
            action,
            subject: subject.into(),
            title: subject.into(),
            choice: "on".into(),
            steps,
        }
    }

    #[test]
    fn undo_returns_to_the_value_before_viro_even_after_several_changes() {
        let (fake, dir) = (Fake::default(), TempDir::new("several"));
        fake.set(setting("a"), Value::Number(7));
        let original = fake.snapshot();
        let mut engine = engine(&fake, &dir);

        set(&mut engine, "t", &[target("a", 1), target("b", 1)]).unwrap();
        set(&mut engine, "t", &[target("a", 2), target("b", 2)]).unwrap();
        assert_eq!(fake.get(&setting("a")), Value::Number(2));

        assert_eq!(undo(&mut engine, "t").unwrap(), Outcome::Verified);
        assert_eq!(fake.snapshot(), original);
        assert!(held(engine.changes()).is_empty());
    }

    #[test]
    fn a_value_set_outside_viro_after_undo_becomes_the_new_original() {
        let (fake, dir) = (Fake::default(), TempDir::new("fresh"));
        let mut engine = engine(&fake, &dir);
        set(&mut engine, "t", &[target("a", 1)]).unwrap();
        undo(&mut engine, "t").unwrap();

        fake.set(setting("a"), Value::Number(9));
        set(&mut engine, "t", &[target("a", 1)]).unwrap();
        undo(&mut engine, "t").unwrap();
        assert_eq!(fake.get(&setting("a")), Value::Number(9));
    }

    #[test]
    fn settings_that_already_match_are_never_claimed() {
        let (fake, dir) = (Fake::default(), TempDir::new("match"));
        fake.set(setting("a"), Value::Number(1));
        let mut engine = engine(&fake, &dir);
        assert_eq!(
            set(&mut engine, "t", &[target("a", 1)]),
            Ok(Outcome::Verified)
        );
        assert!(engine.changes().is_empty());
    }

    #[test]
    fn a_refused_or_ignored_write_puts_everything_back() {
        for ignored in [false, true] {
            let (fake, dir) = (Fake::default(), TempDir::new("refused"));
            fake.set(setting("a"), Value::Number(5));
            let original = fake.snapshot();
            if ignored {
                fake.ignore(setting("b"));
            } else {
                fake.refuse(setting("b"));
            }
            let mut engine = engine(&fake, &dir);
            let outcome = set(&mut engine, "t", &[target("a", 1), target("b", 1)]).unwrap();
            assert!(matches!(outcome, Outcome::RolledBack { .. }), "{outcome:?}");
            assert_eq!(fake.snapshot(), original);
            assert!(held(engine.changes()).is_empty());
        }
    }

    #[test]
    fn a_setting_that_cannot_be_put_back_is_reported_with_the_reason() {
        let fake = Fake::default();
        fake.set(setting("a"), Value::Number(1));
        fake.refuse(setting("a"));
        let step = Step {
            resource: setting("a"),
            before: Value::Number(5),
            after: Value::Number(1),
        };
        assert_eq!(
            put_back(&fake, &[step], "it stopped".into()),
            Outcome::Incomplete {
                reason: "it stopped".into(),
                left: vec![r"HKCU\Software\a (access denied)".into()],
            }
        );
    }

    #[test]
    fn a_change_made_after_the_review_stops_the_work() {
        let (fake, dir) = (Fake::default(), TempDir::new("review"));
        let mut engine = engine(&fake, &dir);
        let steps = steps_to(&fake, &[target("a", 1)]).unwrap();
        fake.set(setting("a"), Value::Number(3));
        assert_eq!(
            engine.run(work(Action::Set, "t", steps)),
            Err(ViroError::ChangedSinceReview)
        );
        assert_eq!(fake.get(&setting("a")), Value::Number(3));
        assert!(engine.changes().is_empty());
    }

    /// Kills the process before and after every write, during both an apply and
    /// an undo, and checks that the next start repairs the PC.
    #[test]
    fn a_crash_at_any_point_is_repaired_on_the_next_start() {
        let targets = [target("a", 1), target("b", 1), target("c", 1)];
        let moments = (1..=3).flat_map(|write| [Crash::Before(write), Crash::After(write)]);
        for moment in moments {
            for crash_in_undo in [false, true] {
                let (fake, dir) = (Fake::default(), TempDir::new("crash"));
                fake.set(setting("a"), Value::Number(5));
                let original = fake.snapshot();

                let mut first = engine(&fake, &dir);
                if crash_in_undo {
                    set(&mut first, "t", &targets).unwrap();
                }
                let expected = fake.snapshot();
                fake.crash(moment);
                let crashed = catch_unwind(AssertUnwindSafe(|| {
                    if crash_in_undo {
                        undo(&mut first, "t")
                    } else {
                        set(&mut first, "t", &targets)
                    }
                }));
                assert!(crashed.is_err(), "{moment:?} did not crash");
                drop(first);
                fake.revive();

                for start in ["first", "second"] {
                    drop(engine(&fake, &dir));
                    assert_eq!(
                        fake.snapshot(),
                        expected,
                        "{moment:?}, undo={crash_in_undo}, {start} start"
                    );
                }
                undo(&mut engine(&fake, &dir), "t").unwrap();
                assert_eq!(fake.snapshot(), original);
            }
        }
    }

    #[test]
    fn recovery_leaves_a_value_something_else_wrote() {
        let (fake, dir) = (Fake::default(), TempDir::new("foreign"));
        let mut first = engine(&fake, &dir);
        fake.crash(Crash::After(1));
        let crashed = catch_unwind(AssertUnwindSafe(|| {
            set(&mut first, "t", &[target("a", 1), target("b", 1)])
        }));
        assert!(crashed.is_err());
        drop(first);
        fake.revive();
        fake.set(setting("a"), Value::Number(99));

        let second = engine(&fake, &dir);
        assert_eq!(fake.get(&setting("a")), Value::Number(99));
        assert!(matches!(
            second.changes()[0].outcome,
            Some(Outcome::Incomplete { .. })
        ));
    }

    #[test]
    fn half_a_line_at_the_end_of_the_history_is_dropped() {
        let (fake, dir) = (Fake::default(), TempDir::new("torn"));
        let mut first = engine(&fake, &dir);
        set(&mut first, "t", &[target("a", 1)]).unwrap();
        drop(first);
        let mut text = std::fs::read(dir.history()).unwrap();
        text.extend_from_slice(br#"{"schema":1,"id":3,"at"#);
        std::fs::write(dir.history(), text).unwrap();

        let mut second = engine(&fake, &dir);
        assert_eq!(second.changes().len(), 1);
        undo(&mut second, "t").unwrap();
        assert_eq!(fake.get(&setting("a")), Value::Absent);
        drop(second);
        assert_eq!(Journal::read(&dir.history()).unwrap().len(), 2);
    }

    #[test]
    fn only_one_copy_can_hold_the_history() {
        let dir = TempDir::new("lock");
        let _first = Journal::open(&dir.history()).unwrap();
        assert!(matches!(
            Journal::open(&dir.history()),
            Err(ViroError::History { .. })
        ));
    }
}
