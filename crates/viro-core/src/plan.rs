//! Turns what the user asked for into an exact list of writes to review.

use std::hash::{DefaultHasher, Hash, Hasher};

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::engine::{Engine, Work, steps_to, steps_to_undo};
use crate::error::{Result, ViroError};
use crate::facts::Facts;
use crate::games::{self, GameSetting};
use crate::journal::{Action, Change, Outcome, Step, held};
use crate::own::Own;
use crate::resource::{Reading, Resource, Scope, System, Target, Value};
use crate::startup::StartupItem;
use crate::tweak::{Restart, Tweak};

/// What the interface may ask for. Only names, never a place or a value. A game
/// is named by its path, and that affects only the current user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Intent {
    Set {
        tweak: String,
        choice: String,
    },
    Startup {
        item: StartupItem,
        enabled: bool,
    },
    Game {
        program: String,
        setting: GameSetting,
        choice: String,
    },
    Own {
        entry: Own,
        enabled: bool,
    },
    /// Returns everything a subject changed to its value before VIRO.
    Undo {
        subject: String,
    },
}

/// A change the user reviewed and agreed to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Approved {
    pub intent: Intent,
    pub fingerprint: String,
}

/// Both history files. Each process writes only its own.
#[derive(Debug, Clone, Copy, Default)]
pub struct Histories<'a> {
    pub user: &'a [Change],
    pub machine: &'a [Change],
}

impl<'a> Histories<'a> {
    pub fn of(&self, scope: Scope) -> &'a [Change] {
        match scope {
            Scope::User => self.user,
            Scope::Machine => self.machine,
        }
    }

    /// Which process changed a subject that VIRO still holds.
    fn holder(&self, subject: &str) -> Option<Scope> {
        [Scope::User, Scope::Machine].into_iter().find(|scope| {
            held(self.of(*scope))
                .values()
                .any(|held| held.subject == subject)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub scope: Scope,
    pub restart: Restart,
    pub work: Work,
}

/// One change as the review shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Review {
    pub intent: Intent,
    pub subject: String,
    pub title: String,
    pub choice: String,
    pub administrator: bool,
    pub restart: Restart,
    /// Empty when the PC is already set this way.
    pub lines: Vec<Line>,
    /// Why this cannot be applied.
    pub problem: Option<String>,
    /// Sent back with the approval, so only what was reviewed can be applied.
    pub fingerprint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Line {
    pub location: String,
    pub before: String,
    pub after: String,
}

impl From<&Step> for Line {
    fn from(step: &Step) -> Self {
        Self {
            location: step.resource.to_string(),
            before: step.before.to_string(),
            after: step.after.to_string(),
        }
    }
}

impl Plan {
    pub fn fingerprint(&self) -> String {
        // Both sides are the same program, so the hash is the same on each.
        let mut hasher = DefaultHasher::new();
        for step in &self.work.steps {
            (&step.resource, &step.before, &step.after).hash(&mut hasher);
        }
        format!("{:016x}", hasher.finish())
    }
}

pub fn plan(
    intent: &Intent,
    system: &impl System,
    facts: &Facts,
    histories: Histories,
) -> Result<Plan> {
    match intent {
        Intent::Set { tweak, choice } => {
            let unknown = |id: &str| ViroError::Unknown { id: id.to_owned() };
            let tweak = catalog::find(tweak).ok_or_else(|| unknown(tweak))?;
            let choice = tweak.choice(choice).ok_or_else(|| unknown(choice))?;
            if let Some(reason) = blocked(tweak, system, facts)? {
                return Err(ViroError::Unsupported { reason });
            }
            Ok(Plan {
                scope: tweak.scope(),
                restart: tweak.restart,
                work: Work {
                    action: Action::Set,
                    subject: tweak.id.into(),
                    title: tweak.title.into(),
                    choice: choice.label.into(),
                    steps: steps_to(system, choice.targets)?,
                },
            })
        }
        Intent::Startup { item, enabled } => Ok(Plan {
            scope: item.scope(),
            restart: Restart::None,
            work: Work {
                action: Action::Set,
                subject: item.subject(),
                title: intent.title(),
                choice: intent.choice(),
                steps: item.steps(*enabled, system)?,
            },
        }),
        Intent::Game {
            program,
            setting,
            choice,
        } => Ok(Plan {
            scope: Scope::User,
            restart: Restart::None,
            work: Work {
                action: Action::Set,
                subject: setting.subject(program),
                title: intent.title(),
                choice: intent.choice(),
                steps: setting.steps(program, choice, system)?,
            },
        }),
        Intent::Own { entry, enabled } => Ok(Plan {
            scope: entry.scope(),
            restart: Restart::None,
            work: Work {
                action: Action::Set,
                subject: intent.subject(),
                title: intent.title(),
                choice: intent.choice(),
                steps: steps_to(system, &[entry.target(*enabled)])?,
            },
        }),
        Intent::Undo { subject } => {
            let scope = histories
                .holder(subject)
                .ok_or_else(|| ViroError::Unsupported {
                    reason: "VIRO has no change to undo here".into(),
                })?;
            let changes = histories.of(scope);
            let title = changes
                .iter()
                .rfind(|change| change.subject == *subject)
                .map_or(subject.as_str(), |change| change.title.as_str());
            Ok(Plan {
                scope,
                restart: catalog::find(subject).map_or(Restart::None, |tweak| tweak.restart),
                work: Work {
                    action: Action::Undo,
                    subject: subject.clone(),
                    title: title.into(),
                    choice: "Before VIRO".into(),
                    steps: steps_to_undo(system, changes, subject)?,
                },
            })
        }
    }
}

/// Works the plan out again and runs it only if it is still what was reviewed.
/// `scope` is the kind of setting this process may write.
pub fn apply<S: System>(
    engine: &mut Engine<S>,
    scope: Scope,
    facts: &Facts,
    approved: &Approved,
) -> Result<Outcome> {
    let mut histories = Histories::default();
    match scope {
        Scope::User => histories.user = engine.changes(),
        Scope::Machine => histories.machine = engine.changes(),
    }
    let plan = plan(&approved.intent, engine.system(), facts, histories)?;
    if plan.scope != scope {
        return Err(ViroError::Unsupported {
            reason: "Another VIRO process handles this setting".into(),
        });
    }
    if plan.fingerprint() != approved.fingerprint {
        return Err(ViroError::ChangedSinceReview);
    }
    engine.run(plan.work)
}

/// Why a tweak cannot be used here: an unmet requirement, or a setting that an
/// organisation manages.
pub fn blocked(tweak: &Tweak, system: &impl System, facts: &Facts) -> Result<Option<String>> {
    if let Some(reason) = tweak.unmet(facts) {
        return Ok(Some(reason));
    }
    for policy in tweak.policy {
        if matches!(system.read(policy)?, Reading::Value(value) if !value.is_absent()) {
            return Ok(Some(format!("Controlled by the policy {policy}")));
        }
    }
    Ok(None)
}

/// Reviews a set of changes in the order they will run.
pub fn review(
    mut intents: Vec<Intent>,
    system: &impl System,
    facts: &Facts,
    histories: Histories,
) -> Vec<Review> {
    intents.sort_by_key(order);
    let system = AfterPlanChange {
        system,
        plan: chosen_plan(&intents),
    };
    intents
        .into_iter()
        .map(|intent| {
            let plan = plan(&intent, &system, facts, histories);
            match plan {
                Ok(plan) => Review {
                    subject: intent.subject(),
                    intent,
                    administrator: plan.scope == Scope::Machine,
                    restart: plan.restart,
                    fingerprint: plan.fingerprint(),
                    lines: plan.work.steps.iter().map(Line::from).collect(),
                    title: plan.work.title,
                    choice: plan.work.choice,
                    problem: None,
                },
                Err(error) => refused(intent, &error),
            }
        })
        .collect()
}

fn refused(intent: Intent, error: &ViroError) -> Review {
    Review {
        subject: intent.subject(),
        title: intent.title(),
        choice: intent.choice(),
        administrator: false,
        restart: Restart::None,
        lines: Vec::new(),
        problem: Some(error.to_string()),
        fingerprint: String::new(),
        intent,
    }
}

impl Intent {
    pub fn subject(&self) -> String {
        match self {
            Self::Set { tweak, .. } => tweak.clone(),
            Self::Startup { item, .. } => item.subject(),
            Self::Game {
                program, setting, ..
            } => setting.subject(program),
            Self::Own { entry, .. } => entry.subject().to_owned(),
            Self::Undo { subject } => subject.clone(),
        }
    }

    fn title(&self) -> String {
        let of_tweak = |id: &str| catalog::find(id).map_or(id, |tweak| tweak.title).to_owned();
        match self {
            Self::Set { tweak, .. } => of_tweak(tweak),
            Self::Startup { item, .. } => {
                let name = item.name.rsplit('\\').next().unwrap_or(&item.name);
                format!("{name} at startup")
            }
            Self::Game {
                program, setting, ..
            } => format!("{} for {}", setting.title(), games::name(program)),
            Self::Own { entry, .. } => entry.title().to_owned(),
            Self::Undo { subject } => of_tweak(subject),
        }
    }

    fn choice(&self) -> String {
        match self {
            Self::Set { tweak, choice } => catalog::find(tweak)
                .and_then(|tweak| tweak.choice(choice))
                .map_or(choice.as_str(), |choice| choice.label)
                .to_owned(),
            Self::Startup { enabled, .. } | Self::Own { enabled, .. } => {
                if *enabled { "On" } else { "Off" }.into()
            }
            Self::Game {
                setting, choice, ..
            } => setting.label(choice).unwrap_or(choice).to_owned(),
            Self::Undo { .. } => "Before VIRO".into(),
        }
    }
}

/// Catalog order. The power plan comes before the settings stored inside it.
fn order(intent: &Intent) -> usize {
    let subject = intent.subject();
    catalog::tweaks()
        .position(|tweak| tweak.id == subject)
        .unwrap_or(usize::MAX)
}

fn chosen_plan(intents: &[Intent]) -> Option<u128> {
    intents.iter().find_map(|intent| match intent {
        Intent::Set { tweak, choice } => catalog::find(tweak)?
            .choice(choice)?
            .targets
            .iter()
            .find_map(|target| match target {
                Target {
                    resource: Resource::PowerPlan,
                    value: Value::Plan(plan),
                    ..
                } => Some(*plan),
                _ => None,
            }),
        Intent::Startup { .. } | Intent::Game { .. } | Intent::Own { .. } | Intent::Undo { .. } => {
            None
        }
    })
}

/// Reviews power settings against the plan that will be active by the time they
/// are written.
struct AfterPlanChange<'a, S> {
    system: &'a S,
    plan: Option<u128>,
}

impl<S: System> System for AfterPlanChange<'_, S> {
    fn resolve(&self, target: &Target) -> Result<Target> {
        let mut target = target.clone();
        if let Resource::Power { plan, .. } = &mut target.resource {
            *plan = plan.or(self.plan);
        }
        self.system.resolve(&target)
    }

    fn read(&self, resource: &Resource) -> Result<Reading> {
        self.system.read(resource)
    }

    fn write(&self, _: &Resource, _: &Value) -> Result<()> {
        unreachable!("a review never writes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use crate::resource::Hive;

    const HIGH_PERFORMANCE: u128 = 0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c;

    fn windows_11() -> Facts {
        Facts {
            build: 26100,
            power_plans: vec![HIGH_PERFORMANCE],
            ..Facts::default()
        }
    }

    fn set(tweak: &str, choice: &str) -> Intent {
        Intent::Set {
            tweak: tweak.into(),
            choice: choice.into(),
        }
    }

    fn one(intent: Intent, fake: &Fake) -> Review {
        review(vec![intent], fake, &windows_11(), Histories::default()).remove(0)
    }

    #[test]
    fn a_review_shows_the_exact_place_and_values() {
        let review = one(set("gaming.game-recording", "off"), &Fake::default());
        assert_eq!(review.title, "Game Bar recording");
        assert!(!review.administrator);
        assert_eq!(
            review.lines[1],
            Line {
                location: r"HKCU\System\GameConfigStore\GameDVR_Enabled".into(),
                before: "not set".into(),
                after: "0".into(),
            }
        );
    }

    #[test]
    fn a_setting_that_windows_already_assumes_needs_no_change() {
        let review = one(set("gaming.game-mode", "on"), &Fake::default());
        assert!(review.lines.is_empty() && review.problem.is_none());
    }

    #[test]
    fn the_fingerprint_changes_when_the_pc_does() {
        let fake = Fake::default();
        let intent = set("gaming.game-mode", "off");
        let first = one(intent.clone(), &fake).fingerprint;
        assert_eq!(one(intent.clone(), &fake).fingerprint, first);
        fake.set(
            Resource::Registry {
                hive: Hive::CurrentUser,
                key: r"Software\Microsoft\GameBar".into(),
                name: "AutoGameModeEnabled".into(),
            },
            Value::Number(1),
        );
        assert_ne!(one(intent, &fake).fingerprint, first);
    }

    #[test]
    fn unsupported_managed_and_unknown_changes_say_why() {
        let fake = Fake::default();
        let old = Facts {
            build: 19045,
            ..Facts::default()
        };
        let intent = set("interface.context-menu", "classic");
        let refused = review(vec![intent], &fake, &old, Histories::default()).remove(0);
        assert_eq!(
            refused.problem.as_deref(),
            Some("Needs Windows build 22000 or later")
        );

        fake.set(
            Resource::Registry {
                hive: Hive::LocalMachine,
                key: r"SOFTWARE\Policies\Microsoft\Windows\GameDVR".into(),
                name: "AllowGameDVR".into(),
            },
            Value::Number(0),
        );
        let managed = one(set("gaming.game-recording", "off"), &fake);
        assert_eq!(
            managed.problem.as_deref(),
            Some(
                r"Controlled by the policy HKLM\SOFTWARE\Policies\Microsoft\Windows\GameDVR\AllowGameDVR"
            )
        );

        assert!(one(set("no.such-tweak", "on"), &fake).problem.is_some());
        assert!(
            one(set("gaming.game-mode", "sideways"), &fake)
                .problem
                .is_some()
        );
    }

    #[test]
    fn power_settings_follow_a_plan_chosen_in_the_same_review() {
        let reviews = review(
            vec![set("power.pci-express", "off"), set("power.plan", "high")],
            &Fake::default(),
            &windows_11(),
            Histories::default(),
        );
        assert_eq!(reviews[0].title, "Power plan");

        let system = AfterPlanChange {
            system: &Fake::default(),
            plan: Some(HIGH_PERFORMANCE),
        };
        let histories = Histories::default();
        let intent = set("power.pci-express", "off");
        let plan = plan(&intent, &system, &windows_11(), histories).unwrap();
        assert!(matches!(
            plan.work.steps[0].resource,
            Resource::Power {
                plan: Some(HIGH_PERFORMANCE),
                ..
            }
        ));
        assert_eq!(reviews[1].fingerprint, plan.fingerprint());
    }

    #[test]
    fn startup_items_and_games_are_reviewed_like_tweaks() {
        let fake = Fake::default();
        let startup = one(
            Intent::Startup {
                item: StartupItem {
                    source: crate::startup::StartupSource::MachineRun,
                    name: "Updater".into(),
                },
                enabled: false,
            },
            &fake,
        );
        assert_eq!(startup.title, "Updater at startup");
        assert!(startup.administrator && startup.lines.len() == 1);

        let game = one(
            Intent::Game {
                program: r"C:\Games\doom.exe".into(),
                setting: GameSetting::Graphics,
                choice: "performance".into(),
            },
            &fake,
        );
        assert_eq!(game.title, "Graphics card for doom");
        assert_eq!(game.choice, "High performance");
        assert!(!game.administrator && game.lines[0].after == "2");
    }

    #[test]
    fn viros_own_entries_are_reviewed_like_tweaks() {
        let fake = Fake::default();
        for (entry, title, administrator) in [
            (Own::Startup, "Start VIRO with Windows", false),
            (Own::MemoryTask, "Clean memory without a prompt", true),
        ] {
            fake.set(Resource::Own(entry), Value::Flag(false));
            assert!(!entry.entry(&fake, false).enabled);
            let switch = |enabled| one(Intent::Own { entry, enabled }, &fake);
            assert!(switch(false).lines.is_empty());
            let review = switch(true);
            assert_eq!(review.title, title);
            assert_eq!(review.choice, "On");
            assert_eq!(review.administrator, administrator);
            assert_eq!(review.lines.len(), 1);
            assert_eq!(review.lines[0].before, "off");
            assert_eq!(review.lines[0].after, "on");
        }
    }

    #[test]
    fn undo_finds_the_history_that_holds_the_change() {
        let resource = Resource::Service {
            name: "MapsBroker".into(),
        };
        let change = Change {
            id: 1,
            at: 0,
            action: Action::Set,
            subject: "services.offline-maps".into(),
            title: "Downloaded Maps Manager".into(),
            choice: "Manual".into(),
            steps: vec![Step {
                resource: resource.clone(),
                before: Value::Number(2),
                after: Value::Number(3),
            }],
            outcome: Some(Outcome::Verified),
        };
        let fake = Fake::default();
        fake.set(resource, Value::Number(3));
        let intent = Intent::Undo {
            subject: "services.offline-maps".into(),
        };
        let machine = [change];
        let histories = Histories {
            user: &[],
            machine: &machine,
        };
        let review = review(vec![intent.clone()], &fake, &windows_11(), histories).remove(0);
        assert!(review.administrator);
        assert_eq!(review.lines[0].after, "2");
        assert!(one(intent, &fake).problem.is_some());
    }

    #[test]
    fn a_change_can_be_undone_after_its_tweak_left_the_catalog() {
        assert!(catalog::find("interface.widgets").is_none());
        let resource = Resource::Registry {
            hive: Hive::LocalMachine,
            key: r"SOFTWARE\Policies\Microsoft\Dsh".into(),
            name: "AllowNewsAndInterests".into(),
        };
        let change = Change {
            id: 1,
            at: 0,
            action: Action::Set,
            subject: "interface.widgets".into(),
            title: "Widgets".into(),
            choice: "Off".into(),
            steps: vec![Step {
                resource: resource.clone(),
                before: Value::KeyMissing(r"SOFTWARE\Policies\Microsoft".into()),
                after: Value::Number(0),
            }],
            outcome: Some(Outcome::Verified),
        };
        let fake = Fake::default();
        fake.set(resource, Value::Number(0));
        let machine = [change];
        let histories = Histories {
            user: &[],
            machine: &machine,
        };
        let intent = Intent::Undo {
            subject: "interface.widgets".into(),
        };
        let review = review(vec![intent], &fake, &windows_11(), histories).remove(0);
        assert!(review.problem.is_none(), "{:?}", review.problem);
        assert_eq!(review.title, "Widgets");
        assert_eq!(review.lines[0].after, "not set");
    }
}
