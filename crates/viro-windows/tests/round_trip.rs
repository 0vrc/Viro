//! Applies and undoes every tweak on real Windows. It changes the machine it
//! runs on, so it runs only where `VIRO_DISPOSABLE_MACHINE` is set to 1, such as
//! a virtual machine or a CI runner.
//!
//! `cargo test -p viro-windows --test round_trip -- --ignored --nocapture`

use viro_core::catalog;
use viro_core::engine::Engine;
use viro_core::journal::{Journal, Outcome};
use viro_core::plan::{Histories, Intent, plan};
use viro_core::resource::{Reading, System, Value};
use viro_core::state::{Current, Started, states};
use viro_core::tweak::Tweak;
use viro_windows::facts::facts;
use viro_windows::settings::Windows;

fn readings(tweak: &Tweak) -> Result<Vec<Value>, String> {
    tweak.choices[0]
        .targets
        .iter()
        .map(|target| {
            let target = Windows.resolve(target).map_err(|error| error.to_string())?;
            match Windows.read(&target.resource) {
                Ok(Reading::Value(value)) => Ok(value),
                Ok(Reading::Unavailable(reason)) => Err(reason),
                Err(error) => Err(error.to_string()),
            }
        })
        .collect()
}

#[test]
#[ignore = "changes real Windows settings"]
fn every_tweak_applies_and_returns_to_exactly_what_it_was() {
    assert_eq!(
        std::env::var("VIRO_DISPOSABLE_MACHINE").as_deref(),
        Ok("1"),
        "refusing to change a machine that is not marked as disposable"
    );
    let folder = std::env::temp_dir().join(format!("viro-round-trip-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let journal = Journal::open(&folder.join("history.jsonl")).unwrap();
    let mut engine = Engine::open(Windows, journal).unwrap();
    let facts = facts();
    let (mut tested, mut skipped, mut failed) = (0, Vec::new(), Vec::new());

    for tweak in catalog::tweaks() {
        let original = match readings(tweak) {
            Ok(original) => original,
            Err(reason) => {
                skipped.push(format!("{}: {reason}", tweak.id));
                continue;
            }
        };
        if let Some(reason) = tweak.unmet(&facts) {
            skipped.push(format!("{}: {reason}", tweak.id));
            continue;
        }
        for choice in tweak.choices {
            let name = format!("{} = {}", tweak.id, choice.id);
            let set = Intent::Set {
                tweak: tweak.id.into(),
                choice: choice.id.into(),
            };
            let undo = Intent::Undo {
                subject: tweak.id.into(),
            };
            let work = plan(&set, &Windows, &facts, Histories::default())
                .unwrap()
                .work;
            if work.steps.is_empty() {
                continue;
            }
            match engine.run(work).unwrap() {
                Outcome::Verified => {}
                outcome => {
                    failed.push(format!("{name}: {outcome:?}"));
                    continue;
                }
            }
            let histories = Histories {
                user: engine.changes(),
                machine: engine.changes(),
            };
            let state = states(&Windows, &facts, Started::default(), histories)
                .into_iter()
                .find(|state| state.id == tweak.id)
                .unwrap();
            if !matches!(state.current, Current::Choice { .. }) {
                failed.push(format!(
                    "{name}: reads as {:?} after applying",
                    state.current
                ));
            }
            let work = plan(&undo, &Windows, &facts, histories).unwrap().work;
            let outcome = engine.run(work).unwrap();
            let now = readings(tweak);
            if outcome != Outcome::Verified || now.as_ref() != Ok(&original) {
                failed.push(format!("{name}: undo gave {now:?}, expected {original:?}"));
            }
            tested += 1;
        }
    }
    let _ = std::fs::remove_dir_all(&folder);

    println!("{tested} choices applied and undone");
    for line in &skipped {
        println!("skipped {line}");
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
    assert!(tested > 0);
}
