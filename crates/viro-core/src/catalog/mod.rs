//! Every tweak VIRO offers, as data. Adding a tweak means adding an entry here.
//! The tests at the bottom are the rules an entry must meet.

/// The short form of an entry. The order is the one a reader needs: what it is,
/// what it does and costs, why to believe it, and what each choice writes.
macro_rules! tweaks {
    ($($id:literal, $category:ident, $title:literal, $effect:literal, $detail:literal,
       $benefit:literal, $downside:literal,
       $impact:ident $tier:ident $risk:ident, $evidence:expr, $requires:expr, $restart:ident,
       default $default:literal, $recommended:expr,
       [$($choice:literal $label:literal $targets:expr),+ $(,)?];)+) => {
        &[$($crate::tweak::Tweak {
            id: $id,
            category: $crate::tweak::Category::$category,
            title: $title,
            effect: $effect,
            detail: $detail,
            benefit: $benefit,
            downside: $downside,
            impact: $crate::tweak::Impact::$impact,
            tier: $crate::tweak::Tier::$tier,
            risk: $crate::tweak::Risk::$risk,
            evidence: $evidence,
            requires: $requires,
            policy: &[],
            restart: $crate::tweak::Restart::$restart,
            choices: &[$($crate::tweak::Choice {
                id: $choice,
                label: $label,
                targets: &$targets,
            }),+],
            windows_default: $default,
            recommended: $recommended,
        }),+]
    };
}

#[cfg(test)]
mod docs;
mod gaming;
mod input;
mod interface;
mod network;
mod power;
mod privacy;
mod profiles;
mod rejected;
mod services;
mod system;

use crate::resource::{Hive, Resource, StartType, Target, Text, Value};
use crate::tweak::Tweak;

pub use profiles::{PROFILES, Profile};
pub use rejected::{REJECTED, Rejected};

static GROUPS: [&[Tweak]; 12] = [
    gaming::TWEAKS,
    power::TWEAKS,
    input::TWEAKS,
    network::TWEAKS,
    interface::TWEAKS,
    privacy::TWEAKS,
    services::TWEAKS,
    gaming::MORE,
    power::MORE,
    network::MORE,
    services::MORE,
    system::TWEAKS,
];

pub fn tweaks() -> impl Iterator<Item = &'static Tweak> {
    GROUPS.iter().flat_map(|group| group.iter())
}

pub fn find(id: &str) -> Option<&'static Tweak> {
    tweaks().find(|tweak| tweak.id == id)
}

/// The published settings of WinUtil, the widely used open source tool.
const WINUTIL: &str = "https://github.com/ChrisTitusTech/winutil/blob/main/config/tweaks.json";

const ABSENT: &[Value] = &[Value::Absent];

const fn text(value: &'static str) -> Text {
    Text::Borrowed(value)
}

const fn target(resource: Resource, value: Value, also: &'static [Value]) -> Target {
    Target {
        resource,
        value,
        also,
    }
}

const fn registry(hive: Hive, key: &'static str, name: &'static str) -> Resource {
    Resource::Registry {
        hive,
        key: text(key),
        name: text(name),
    }
}

/// A number under the current user.
const fn user(key: &'static str, name: &'static str, value: u32) -> Target {
    target(
        registry(Hive::CurrentUser, key, name),
        Value::Number(value),
        &[],
    )
}

/// A number that Windows also assumes when the value is missing.
const fn user_default(key: &'static str, name: &'static str, value: u32) -> Target {
    target(
        registry(Hive::CurrentUser, key, name),
        Value::Number(value),
        ABSENT,
    )
}

const fn machine(key: &'static str, name: &'static str, value: u32) -> Target {
    target(
        registry(Hive::LocalMachine, key, name),
        Value::Number(value),
        &[],
    )
}

/// No machine value, which leaves the decision to Windows.
const fn machine_unset(key: &'static str, name: &'static str) -> Target {
    target(registry(Hive::LocalMachine, key, name), Value::Absent, &[])
}

const fn user_unset(key: &'static str, name: &'static str) -> Target {
    target(registry(Hive::CurrentUser, key, name), Value::Absent, &[])
}

/// A number that Windows also assumes when the value is missing.
const fn machine_default(key: &'static str, name: &'static str, value: u32) -> Target {
    target(
        registry(Hive::LocalMachine, key, name),
        Value::Number(value),
        ABSENT,
    )
}

const fn service(name: &'static str, start: StartType) -> Target {
    target(
        Resource::Service { name: text(name) },
        Value::Start(start),
        &[],
    )
}

const fn power(group: u128, setting: u128, value: Value) -> Target {
    target(
        Resource::Power {
            plan: None,
            group,
            setting,
        },
        value,
        &[],
    )
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::*;
    use crate::tweak::{Evidence, Impact, Risk, Tier};

    /// Anything that keeps a PC secure or able to start. No tweak may write here.
    const PROTECTED: &[&str] = &[
        "windefend",
        "wdnissvc",
        "wscsvc",
        "securityhealthservice",
        "mpssvc",
        "service bfe",
        "wuauserv",
        "usosvc",
        "service bits",
        "cryptsvc",
        "trustedinstaller",
        "rpcss",
        "dcomlaunch",
        "eventlog",
        "lsass",
        "samss",
        "winmgmt",
        "service dhcp",
        "dnscache",
        "service nsi",
        "windows defender",
        "deviceguard",
        "windowsfirewall",
        "featuresettingsoverride",
        "mitigationoptions",
        "enablelua",
    ];

    #[test]
    fn every_entry_is_complete() {
        for tweak in tweaks() {
            let id = tweak.id;
            assert!(!tweak.title.ends_with('.'), "{id}");
            for text in [tweak.effect, tweak.detail, tweak.benefit, tweak.downside] {
                assert!(text.ends_with('.'), "{id}: \"{text}\" is not a sentence");
                assert!(!text.contains('\u{2014}'), "{id} uses a long dash");
            }
            assert!(tweak.choices.len() >= 2, "{id} offers no choice");
            assert!(
                tweak.choice(tweak.windows_default).is_some(),
                "{id} has no Windows default"
            );
            if let Some(recommended) = tweak.recommended {
                assert!(
                    tweak.choice(recommended).is_some(),
                    "{id} recommends nothing"
                );
            }
            assert_eq!(
                tweak.recommended.is_some(),
                tweak.tier == Tier::Recommended,
                "{id}: only Recommended tweaks have a recommendation"
            );
        }
    }

    #[test]
    fn evidence_matches_the_tier() {
        for tweak in tweaks() {
            let id = tweak.id;
            match tweak.evidence {
                Evidence::Documented(url) => assert!(url.starts_with("https://"), "{id}"),
                Evidence::WindowsSetting(place) => assert!(!place.is_empty(), "{id}"),
                Evidence::Community(url) => {
                    assert!(url.starts_with("https://"), "{id}");
                    assert!(tweak.tier > Tier::Optional, "{id} needs better evidence");
                }
            }
            if tweak.tier == Tier::Recommended {
                assert_eq!(tweak.risk, Risk::Low, "{id} is too risky to recommend");
            }
        }
    }

    #[test]
    fn ids_are_unique_and_plain() {
        let mut seen = HashSet::new();
        for tweak in tweaks() {
            assert!(seen.insert(tweak.id), "{} appears twice", tweak.id);
            assert!(
                tweak
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b == b'-' || b == b'.'),
                "{}",
                tweak.id
            );
            let choices: HashSet<_> = tweak.choices.iter().map(|choice| choice.id).collect();
            assert_eq!(choices.len(), tweak.choices.len(), "{}", tweak.id);
        }
    }

    /// Two tweaks can never fight over a setting, because each setting belongs
    /// to exactly one tweak.
    #[test]
    fn each_setting_belongs_to_one_tweak() {
        let mut owners: HashMap<&Resource, &str> = HashMap::new();
        for tweak in tweaks() {
            for target in tweak.choices.iter().flat_map(|choice| choice.targets) {
                let owner = owners.entry(&target.resource).or_insert(tweak.id);
                assert_eq!(*owner, tweak.id, "{} has two owners", target.resource);
            }
        }
    }

    #[test]
    fn a_tweak_is_written_by_one_process() {
        for tweak in tweaks() {
            for target in tweak.choices.iter().flat_map(|choice| choice.targets) {
                assert_eq!(target.resource.scope(), tweak.scope(), "{}", tweak.id);
            }
        }
    }

    /// Switching choices must overwrite everything the previous choice wrote.
    #[test]
    fn every_choice_covers_the_same_settings() {
        for tweak in tweaks() {
            let settings = |index: usize| -> HashSet<&Resource> {
                let targets = tweak.choices[index].targets;
                targets.iter().map(|target| &target.resource).collect()
            };
            for index in 1..tweak.choices.len() {
                assert_eq!(settings(0), settings(index), "{}", tweak.id);
            }
        }
    }

    #[test]
    fn nothing_touches_security_or_core_services() {
        for tweak in tweaks() {
            for target in tweak.choices.iter().flat_map(|choice| choice.targets) {
                let place = target.resource.to_string().to_lowercase();
                for protected in PROTECTED {
                    assert!(!place.contains(protected), "{} writes to {place}", tweak.id);
                }
            }
        }
    }

    #[test]
    fn profiles_use_real_and_moderate_tweaks() {
        for profile in PROFILES {
            for (id, choice) in profile.choices {
                let tweak = find(id).unwrap_or_else(|| panic!("{id} does not exist"));
                assert!(
                    tweak.choice(choice).is_some(),
                    "{id} has no choice {choice}"
                );
                assert!(tweak.tier < Tier::Experimental, "{id} is experimental");
                assert!(tweak.risk < Risk::High, "{id} is too risky for a profile");
            }
        }
    }

    #[test]
    fn balanced_is_exactly_the_recommendations() {
        let balanced: HashMap<_, _> = PROFILES[0].choices.iter().copied().collect();
        let recommended: HashMap<_, _> = tweaks()
            .filter_map(|tweak| Some((tweak.id, tweak.recommended?)))
            .collect();
        assert_eq!(PROFILES[0].id, "balanced");
        assert_eq!(balanced, recommended);
    }

    #[test]
    fn tweaks_without_a_performance_effect_promise_none() {
        for tweak in tweaks().filter(|tweak| tweak.impact == Impact::None) {
            let benefit = tweak.benefit.to_lowercase();
            assert!(!benefit.contains("fps"), "{}", tweak.id);
        }
    }
}
