//! Cleaning memory. It changes no setting, so there is nothing to undo. Windows
//! fills the memory again as programs need it.

use std::fmt;
use std::ops::RangeInclusive;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::{Result, ViroError};

/// A part of memory that VIRO can empty, in the order it works. What programs
/// give back moves to the lists that come later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Area {
    WorkingSets,
    SystemFileCache,
    ModifiedFileCache,
    ModifiedPageList,
    StandbyList,
    LowPriorityStandbyList,
    RegistryCache,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct AreaInfo {
    pub area: Area,
    pub title: &'static str,
    pub detail: &'static str,
    pub cost: &'static str,
    /// Microsoft documents the Windows call behind it.
    pub documented: bool,
    /// It can hold up the whole PC for a moment, so it never runs by itself.
    pub freezes: bool,
}

pub const AREAS: &[AreaInfo] = &[
    AreaInfo {
        area: Area::WorkingSets,
        title: "Working set",
        detail: "Asks every program to give back memory it is not using right now. Programs that Windows protects are skipped.",
        cost: "Programs can be slower for a moment while they take back what they need.",
        documented: true,
        freezes: false,
    },
    AreaInfo {
        area: Area::SystemFileCache,
        title: "System file cache",
        detail: "Parts of files that Windows itself holds in memory.",
        cost: "Opening the same files again can be slower once.",
        documented: true,
        freezes: false,
    },
    AreaInfo {
        area: Area::ModifiedFileCache,
        title: "Modified file cache",
        detail: "Changes to files that wait in memory. VIRO asks Windows to write them to the drives now.",
        cost: "The drives are busy for a moment.",
        documented: true,
        freezes: false,
    },
    AreaInfo {
        area: Area::ModifiedPageList,
        title: "Modified page list",
        detail: "Changed memory that programs gave back. VIRO asks Windows to write it to the page file now.",
        cost: "The PC can freeze for a moment while the drive writes.",
        documented: false,
        freezes: true,
    },
    AreaInfo {
        area: Area::StandbyList,
        title: "Standby list",
        detail: "Files and programs that Windows keeps ready. This memory is already free for any program to use.",
        cost: "Windows reads the same files from disk again, and the PC can freeze for a moment.",
        documented: false,
        freezes: true,
    },
    AreaInfo {
        area: Area::LowPriorityStandbyList,
        title: "Standby list without priority",
        detail: "Only the part of the standby list that Windows would give up first.",
        cost: "Windows reads some files from disk again.",
        documented: false,
        freezes: false,
    },
    AreaInfo {
        area: Area::RegistryCache,
        title: "Registry cache",
        detail: "Changes to the registry that wait in memory. VIRO asks Windows to write them to disk now.",
        cost: "It frees very little memory.",
        documented: false,
        freezes: false,
    },
];

impl Area {
    pub fn info(self) -> &'static AreaInfo {
        AREAS
            .iter()
            .find(|info| info.area == self)
            .expect("a test checks that every area is listed")
    }
}

/// How emptying one area ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Emptied {
    pub area: Area,
    /// Why Windows did not do it.
    pub problem: Option<ViroError>,
}

/// What the memory of this PC holds, in bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct MemoryUse {
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub total: u64,
    /// Any program can have this at once. It includes the standby list.
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub available: u64,
    /// Free to use, and still holds something Windows may need again.
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub standby: u64,
    /// Waits to be written to a drive.
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub modified: u64,
}

impl MemoryUse {
    pub fn used_percent(&self) -> u8 {
        let used = self.total.saturating_sub(self.available);
        u8::try_from(used * 100 / self.total.max(1)).unwrap_or(100)
    }
}

/// What asked for a clean.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Trigger {
    Button,
    Tray,
    Shortcut,
    Limit,
    Interval,
}

impl Trigger {
    /// Nobody asked for it at this moment.
    pub fn by_itself(self) -> bool {
        matches!(self, Self::Limit | Self::Interval)
    }
}

/// One clean, as the page lists it. This list is also VIRO's log of cleaning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct MemoryClean {
    /// Milliseconds since 1970, UTC.
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub at: u64,
    pub trigger: Trigger,
    pub before: MemoryUse,
    pub after: MemoryUse,
    pub areas: Vec<Emptied>,
}

impl MemoryClean {
    /// What a notification says about it.
    pub fn summary(&self) -> String {
        if self.areas.iter().all(|area| area.problem.is_some()) {
            return "Memory was not cleaned. The Memory page in VIRO says why.".into();
        }
        let (before, after) = (self.before.used_percent(), self.after.used_percent());
        if after < before {
            format!("{after}% of the memory is in use now. It was {before}%.")
        } else {
            format!("{after}% of the memory is in use, as before.")
        }
    }
}

const LIMITS: RangeInclusive<u8> = 50..=95;
/// In minutes. Cleaning more often would slow the PC down.
const INTERVALS: RangeInclusive<u16> = 5..=1440;

/// What the person chose for cleaning, and for VIRO without its window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct MemorySettings {
    pub areas: Vec<Area>,
    /// Clean when more than `limit` percent of the memory is in use.
    pub at_limit: bool,
    pub limit: u8,
    /// Clean every `interval` minutes.
    pub at_interval: bool,
    pub interval: u16,
    pub use_shortcut: bool,
    pub shortcut: Shortcut,
    pub notify: bool,
    /// No window opens when Windows starts VIRO.
    pub start_in_tray: bool,
    pub close_to_tray: bool,
    pub minimise_to_tray: bool,
}

impl Default for MemorySettings {
    fn default() -> Self {
        Self {
            areas: AREAS
                .iter()
                .filter(|info| info.documented)
                .map(|info| info.area)
                .collect(),
            at_limit: false,
            limit: 85,
            at_interval: false,
            interval: 15,
            use_shortcut: false,
            shortcut: Shortcut::default(),
            notify: false,
            start_in_tray: true,
            close_to_tray: false,
            minimise_to_tray: false,
        }
    }
}

impl MemorySettings {
    /// Refuses anything the page could not have offered.
    pub fn checked(mut self) -> Result<Self> {
        if !LIMITS.contains(&self.limit) {
            return Err(refused("The limit must be between 50% and 95%"));
        }
        if !INTERVALS.contains(&self.interval) {
            return Err(refused("The time must be between 5 minutes and one day"));
        }
        self.shortcut.check()?;
        self.areas.sort_unstable();
        self.areas.dedup();
        Ok(self)
    }

    /// What a clean may empty. One that nobody asked for must not freeze the PC.
    pub fn areas_for(&self, trigger: Trigger) -> Vec<Area> {
        self.areas
            .iter()
            .copied()
            .filter(|area| !(trigger.by_itself() && area.info().freezes))
            .collect()
    }

    pub fn cleans_by_itself(&self) -> bool {
        self.at_limit || self.at_interval
    }
}

/// Decides when VIRO cleans by itself. It has no clock, so a test can say what
/// time it is. Every time counts from the start of VIRO.
#[derive(Debug, Default)]
pub struct Schedule {
    /// The interval counts from here.
    from: Duration,
    cleaned: Duration,
    /// Use has stayed over the limit since the last clean.
    held: bool,
}

impl Schedule {
    /// The least time between a clean and the next one that the limit starts.
    const PAUSE: Duration = Duration::from_mins(5);

    /// Call this after every clean, whatever asked for it.
    pub fn cleaned(&mut self, now: Duration) {
        self.from = now;
        self.cleaned = now;
        self.held = true;
    }

    /// Starts the interval again, for when someone changes it.
    pub fn restart(&mut self, now: Duration) {
        self.from = now;
    }

    pub fn due(
        &mut self,
        settings: &MemorySettings,
        used_percent: u8,
        now: Duration,
    ) -> Option<Trigger> {
        let over = used_percent > settings.limit;
        self.held &= over;
        // Without `held`, a program that needs the memory would cause one clean
        // after another.
        if settings.at_limit && over && !self.held && now - self.cleaned >= Self::PAUSE {
            return Some(Trigger::Limit);
        }
        let interval = Duration::from_mins(settings.interval.into());
        (settings.at_interval && now - self.from >= interval).then_some(Trigger::Interval)
    }
}

/// Keys that start a clean in every program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// A letter, a digit, or `F1` to `F24`.
    pub key: String,
}

impl Default for Shortcut {
    fn default() -> Self {
        Self {
            ctrl: true,
            alt: false,
            shift: false,
            key: "F1".into(),
        }
    }
}

impl Shortcut {
    /// The number Windows has for the key, or `None` when VIRO does not offer it.
    pub fn code(&self) -> Option<u16> {
        const F1: u16 = 0x70;
        if let [letter @ (b'A'..=b'Z' | b'0'..=b'9')] = self.key.as_bytes() {
            return Some((*letter).into());
        }
        let number: u16 = self.key.strip_prefix('F')?.parse().ok()?;
        (1..=24).contains(&number).then_some(F1 + number - 1)
    }

    /// Says why these keys cannot work. Windows reports a shortcut that another
    /// program has registered only when VIRO asks for it.
    pub fn check(&self) -> Result<()> {
        let held = [self.ctrl, self.alt, self.shift]
            .into_iter()
            .filter(|held| *held)
            .count();
        let types = self.key.len() == 1;
        let reason = if self.code().is_none() {
            "VIRO cannot use this key. Use a letter, a digit or a function key"
        } else if self.key == "F12" {
            "Windows keeps F12 for debuggers"
        } else if self.alt && self.key == "F4" {
            "Alt + F4 closes programs"
        } else if held == 0 {
            "Hold Ctrl, Alt or Shift too"
        } else if types && held < 2 {
            "Hold two of Ctrl, Alt and Shift. Programs use the shorter ones themselves"
        } else if types && self.ctrl && self.alt && !self.shift {
            "On many keyboards Ctrl and Alt together type characters such as @"
        } else {
            return Ok(());
        };
        Err(refused(reason))
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (held, name) in [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
        ] {
            if held {
                write!(f, "{name} + ")?;
            }
        }
        f.write_str(&self.key)
    }
}

fn refused(reason: &str) -> ViroError {
    ViroError::Unsupported {
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Area; 7] = [
        Area::WorkingSets,
        Area::SystemFileCache,
        Area::ModifiedFileCache,
        Area::ModifiedPageList,
        Area::StandbyList,
        Area::LowPriorityStandbyList,
        Area::RegistryCache,
    ];

    fn minutes(minutes: u64) -> Duration {
        Duration::from_mins(minutes)
    }

    fn shortcut(held: &str, key: &str) -> Shortcut {
        Shortcut {
            ctrl: held.contains('c'),
            alt: held.contains('a'),
            shift: held.contains('s'),
            key: key.into(),
        }
    }

    #[test]
    fn every_area_is_listed_once_in_the_order_it_runs() {
        let listed: Vec<Area> = AREAS.iter().map(|info| info.area).collect();
        assert_eq!(listed, ALL);
        assert!(listed.is_sorted());
        for info in AREAS {
            for text in [info.detail, info.cost] {
                assert!(text.ends_with('.') && !text.contains('\u{2014}'), "{text}");
            }
        }
    }

    #[test]
    fn a_new_user_gets_documented_areas_and_nothing_that_runs_by_itself() {
        let settings = MemorySettings::default();
        assert_eq!(
            settings.areas,
            [
                Area::WorkingSets,
                Area::SystemFileCache,
                Area::ModifiedFileCache
            ]
        );
        assert!(!settings.cleans_by_itself() && !settings.use_shortcut && !settings.notify);
        assert!(!settings.close_to_tray && !settings.minimise_to_tray);
        assert_eq!((settings.limit, settings.interval), (85, 15));
        assert_eq!(settings.shortcut.to_string(), "Ctrl + F1");
        assert_eq!(settings.clone().checked().unwrap(), settings);
    }

    #[test]
    fn areas_that_freeze_run_only_when_someone_asks() {
        let settings = MemorySettings {
            areas: ALL.to_vec(),
            ..MemorySettings::default()
        };
        for trigger in [Trigger::Button, Trigger::Tray, Trigger::Shortcut] {
            assert_eq!(settings.areas_for(trigger), ALL);
        }
        for trigger in [Trigger::Limit, Trigger::Interval] {
            let areas = settings.areas_for(trigger);
            assert_eq!(areas.len(), 5);
            assert!(!areas.contains(&Area::ModifiedPageList));
            assert!(!areas.contains(&Area::StandbyList));
        }
    }

    #[test]
    fn settings_out_of_range_are_refused_and_areas_are_put_in_order() {
        let with = |change: fn(&mut MemorySettings)| {
            let mut settings = MemorySettings::default();
            change(&mut settings);
            settings.checked()
        };
        assert!(with(|settings| settings.limit = 49).is_err());
        assert!(with(|settings| settings.limit = 96).is_err());
        assert!(with(|settings| settings.interval = 4).is_err());
        assert!(with(|settings| settings.interval = 1441).is_err());
        assert!(with(|settings| settings.shortcut.ctrl = false).is_err());
        let settings = with(|settings| {
            settings.areas = vec![Area::StandbyList, Area::WorkingSets, Area::StandbyList];
        });
        assert_eq!(
            settings.unwrap().areas,
            [Area::WorkingSets, Area::StandbyList]
        );
    }

    #[test]
    fn saved_settings_from_another_version_keep_what_is_known() {
        let saved = r#"{"limit":70,"atLimit":true,"somethingNew":1}"#;
        let settings: MemorySettings = serde_json::from_str(saved).unwrap();
        assert_eq!(
            settings,
            MemorySettings {
                limit: 70,
                at_limit: true,
                ..MemorySettings::default()
            }
        );
    }

    #[test]
    fn the_limit_cleans_once_until_use_has_dropped_below_it() {
        let settings = MemorySettings {
            at_limit: true,
            ..MemorySettings::default()
        };
        let mut schedule = Schedule::default();
        assert_eq!(
            schedule.due(&settings, 90, minutes(4)),
            None,
            "just started"
        );
        assert_eq!(
            schedule.due(&settings, 85, minutes(5)),
            None,
            "at the limit"
        );
        assert_eq!(
            schedule.due(&settings, 86, minutes(5)),
            Some(Trigger::Limit)
        );
        schedule.cleaned(minutes(5));
        assert_eq!(schedule.due(&settings, 90, minutes(60)), None, "still over");
        assert_eq!(schedule.due(&settings, 60, minutes(61)), None);
        assert_eq!(
            schedule.due(&settings, 90, minutes(62)),
            Some(Trigger::Limit)
        );
    }

    #[test]
    fn the_limit_leaves_five_minutes_after_any_clean() {
        let settings = MemorySettings {
            at_limit: true,
            ..MemorySettings::default()
        };
        let mut schedule = Schedule::default();
        schedule.cleaned(minutes(30));
        assert_eq!(schedule.due(&settings, 60, minutes(31)), None);
        assert_eq!(schedule.due(&settings, 90, minutes(34)), None);
        assert_eq!(
            schedule.due(&settings, 90, minutes(35)),
            Some(Trigger::Limit)
        );
    }

    #[test]
    fn the_interval_counts_from_the_last_clean_or_change() {
        let settings = MemorySettings {
            at_interval: true,
            ..MemorySettings::default()
        };
        let mut schedule = Schedule::default();
        assert_eq!(schedule.due(&settings, 20, minutes(14)), None);
        assert_eq!(
            schedule.due(&settings, 20, minutes(15)),
            Some(Trigger::Interval)
        );
        schedule.cleaned(minutes(20));
        assert_eq!(schedule.due(&settings, 20, minutes(34)), None);
        schedule.restart(minutes(34));
        assert_eq!(schedule.due(&settings, 20, minutes(48)), None);
        assert_eq!(
            schedule.due(&settings, 20, minutes(49)),
            Some(Trigger::Interval)
        );
    }

    #[test]
    fn nothing_is_due_while_both_conditions_are_off() {
        let settings = MemorySettings::default();
        assert_eq!(Schedule::default().due(&settings, 100, minutes(6000)), None);
    }

    #[test]
    fn a_shortcut_needs_keys_that_do_not_break_other_programs() {
        for (held, key, code) in [
            ("c", "F1", 0x70),
            ("s", "F24", 0x87),
            ("cs", "M", 0x4d),
            ("as", "0", 0x30),
            ("cas", "Q", 0x51),
        ] {
            let shortcut = shortcut(held, key);
            assert_eq!(shortcut.check(), Ok(()), "{shortcut}");
            assert_eq!(shortcut.code(), Some(code), "{shortcut}");
        }
        for (held, key) in [
            ("", "F1"),
            ("c", "C"),
            ("s", "A"),
            ("ca", "Q"),
            ("c", "F12"),
            ("a", "F4"),
            ("ca", "F4"),
            ("cs", "F25"),
            ("cs", "F0"),
            ("cs", "m"),
            ("cs", ""),
            ("cs", "Enter"),
        ] {
            assert!(shortcut(held, key).check().is_err(), "{held} {key}");
        }
        // One key that is both a letter and the start of a function key.
        assert_eq!(shortcut("cs", "F").code(), Some(0x46));
    }

    #[test]
    fn a_notification_never_claims_more_than_the_numbers_show() {
        let memory = |available| MemoryUse {
            total: 1000,
            available,
            ..MemoryUse::default()
        };
        let clean = |before, after, problem: Option<ViroError>| MemoryClean {
            at: 0,
            trigger: Trigger::Button,
            before: memory(before),
            after: memory(after),
            areas: vec![Emptied {
                area: Area::WorkingSets,
                problem,
            }],
        };
        assert_eq!(
            clean(290, 420, None).summary(),
            "58% of the memory is in use now. It was 71%."
        );
        assert_eq!(
            clean(420, 400, None).summary(),
            "60% of the memory is in use, as before."
        );
        assert!(
            clean(290, 290, Some(ViroError::ElevationDeclined))
                .summary()
                .starts_with("Memory was not cleaned.")
        );
    }
}
