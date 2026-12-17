//! Writes `docs/tweaks.md` from the catalog whenever the tests run, so the
//! document cannot say something else than the program does. CI checks for it.

use std::fmt::Write;

use super::{PROFILES, REJECTED, find, tweaks};
use crate::resource::Scope;
use crate::tweak::{Category, Evidence, Restart, Tweak};

const CATEGORIES: [(Category, &str); 8] = [
    (Category::Gaming, "Gaming"),
    (Category::Power, "Power"),
    (Category::Input, "Input"),
    (Category::Network, "Network"),
    (Category::Interface, "Interface"),
    (Category::Privacy, "Privacy"),
    (Category::Services, "Services"),
    (Category::Updates, "Updates"),
];

fn describe(tweak: &Tweak) -> String {
    let label = |id| tweak.choice(id).map_or("", |choice| choice.label);
    let evidence = match tweak.evidence {
        Evidence::Documented(url) => format!("[Documentation]({url})"),
        Evidence::WindowsSetting(place) => format!("The same switch is in Windows: {place}"),
        Evidence::Community(url) => {
            format!("[Community source]({url}), not confirmed by Microsoft")
        }
    };
    let restart = match tweak.restart {
        Restart::None => "Takes effect at once.",
        Restart::Explorer => "Takes effect after Explorer restarts.",
        Restart::SignOut => "Takes effect after signing out.",
        Restart::Reboot => "Takes effect after a restart.",
    };
    let scope = match tweak.scope() {
        Scope::User => "Your account only.",
        Scope::Machine => "Every account on the PC, and needs administrator access.",
    };
    let choices: Vec<&str> = tweak.choices.iter().map(|choice| choice.label).collect();
    let recommended = tweak.recommended.map_or(String::new(), |id| {
        format!(" VIRO recommends {}.", label(id))
    });
    let mut text = format!(
        "### {}\n\n`{}`, {:?}, {:?} risk\n\n{} {}\n\n- **Benefit.** {}\n- **Downside.** {}\n\
         - **Choices.** {}. The Windows default is {}.{recommended}\n\
         - **Applies to.** {scope} {restart}\n- **Evidence.** {evidence}.\n- **Writes.**\n",
        tweak.title,
        tweak.id,
        tweak.tier,
        tweak.risk,
        tweak.effect,
        tweak.detail,
        tweak.benefit,
        tweak.downside,
        choices.join(", "),
        label(tweak.windows_default),
    );
    for target in tweak.choices[0].targets {
        let _ = writeln!(text, "  - `{}`", target.resource);
    }
    text
}

fn document() -> String {
    let mut text = format!(
        "# Tweaks\n\n<!-- Written by `cargo test -p viro-core` from crates/viro-core/src/catalog. \
         Do not edit. -->\n\nVIRO offers {} tweaks. Each one can be undone, and undo returns the \
         exact value\nthat was there before VIRO.\n",
        tweaks().count()
    );
    for (category, name) in CATEGORIES {
        let _ = write!(text, "\n## {name}\n");
        for tweak in tweaks().filter(|tweak| tweak.category == category) {
            let _ = write!(text, "\n{}", describe(tweak));
        }
    }
    text += "\n## Profiles\n";
    for profile in PROFILES {
        let _ = write!(
            text,
            "\n### {}\n\n{} {}\n\n",
            profile.title, profile.summary, profile.cost
        );
        for (id, choice) in profile.choices {
            let tweak = find(id).unwrap();
            let label = tweak.choice(choice).unwrap().label;
            let _ = writeln!(text, "- {}: {label}", tweak.title);
        }
    }
    text += "\n## Tweaks VIRO refuses\n\n| Tweak | Verdict | Why |\n|---|---|---|\n";
    for entry in REJECTED {
        let _ = writeln!(
            text,
            "| {} | {:?} | {} |",
            entry.title, entry.verdict, entry.reason
        );
    }
    text
}

#[test]
fn the_document_lists_every_tweak() {
    let text = document();
    for tweak in tweaks() {
        assert!(text.contains(&format!("`{}`", tweak.id)), "{}", tweak.id);
    }
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/tweaks.md");
    std::fs::write(file, text).unwrap();
}
