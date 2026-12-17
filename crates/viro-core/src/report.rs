//! What VIRO reads about this PC, and the observations it draws from it.

use serde::{Deserialize, Serialize};

/// A reading, or the reason there is none. A value is never estimated.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum Probe<T> {
    Known(T),
    Unknown(String),
}

impl<T> Probe<T> {
    pub fn known(&self) -> Option<&T> {
        match self {
            Self::Known(value) => Some(value),
            Self::Unknown(_) => None,
        }
    }
}

impl<T> From<crate::error::Result<T>> for Probe<T> {
    fn from(result: crate::error::Result<T>) -> Self {
        match result {
            Ok(value) => Self::Known(value),
            Err(error) => Self::Unknown(error.to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub windows: WindowsInfo,
    pub board: Probe<Board>,
    pub processor: Probe<Processor>,
    pub graphics: Probe<Vec<Graphics>>,
    pub displays: Probe<Vec<Display>>,
    pub memory: Probe<Memory>,
    pub drives: Probe<Vec<Drive>>,
    pub network: Probe<Network>,
    pub power: Probe<Power>,
    pub security: Security,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct WindowsInfo {
    /// Such as "Windows 11 Pro 25H2".
    pub name: String,
    /// Such as "26200.1234".
    pub build: String,
    /// Milliseconds since 1970, UTC.
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub started: u64,
}

/// Empty texts are ones the maker did not fill in.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Board {
    pub computer: String,
    pub board: String,
    pub firmware: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Processor {
    pub name: String,
    pub cores: u32,
    /// Cores of a slower kind, as in Intel's hybrid processors.
    pub efficiency_cores: u32,
    pub threads: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Graphics {
    /// Identifies the card until Windows restarts.
    #[serde(skip)]
    pub id: i64,
    pub name: String,
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub dedicated_bytes: u64,
    pub driver: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Display {
    pub name: String,
    pub built_in: bool,
    pub width: u32,
    pub height: u32,
    pub refresh: u32,
    /// The fastest the display offers at this same resolution.
    pub highest_refresh: u32,
    /// The card it is connected to.
    #[serde(skip)]
    pub graphics: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Memory {
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub usable_bytes: u64,
    /// Empty when the firmware does not describe them.
    pub modules: Vec<Module>,
    pub slots: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Module {
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub bytes: u64,
    pub kind: String,
    /// Can be taken out, unlike memory soldered to the board.
    pub removable: bool,
    /// Megatransfers a second. Zero when the firmware does not say.
    pub rated_speed: u32,
    pub speed: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Drive {
    pub letter: char,
    pub model: Option<String>,
    pub kind: DriveKind,
    /// Holds Windows.
    pub system: bool,
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub bytes: u64,
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub free_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum DriveKind {
    Nvme,
    Ssd,
    HardDisk,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Network {
    pub name: String,
    pub adapter: String,
    pub kind: NetworkKind,
    /// Zero when Windows does not know.
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub bits_per_second: u64,
    /// The driver offers one gigabit a second or more. Only known for wired.
    pub supports_gigabit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum NetworkKind {
    Wired,
    Wireless,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Power {
    pub plugged_in: bool,
    /// `None` without a battery.
    pub battery_percent: Option<u8>,
}

/// Shown only. VIRO does not change these.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Security {
    pub memory_integrity: Probe<bool>,
    pub secure_boot: Probe<bool>,
}

/// Something worth a look. Each says when it is normal, because a reading alone
/// cannot tell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub id: &'static str,
    pub title: String,
    pub detail: &'static str,
    pub normal: &'static str,
    /// The Windows page that deals with it.
    pub page: Option<Page>,
}

/// Windows pages VIRO can open. The address stays on this side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export, rename = "WindowsPage"))]
#[serde(rename_all = "camelCase")]
pub enum Page {
    Display,
    Storage,
    CoreIsolation,
}

impl Page {
    pub fn address(self) -> &'static str {
        match self {
            Self::Display => "ms-settings:display-advanced",
            Self::Storage => "ms-settings:storagesense",
            Self::CoreIsolation => "windowsdefender://coreisolation",
        }
    }
}

const GB: u64 = 1 << 30;

pub fn findings(report: &Report) -> Vec<Finding> {
    let mut found = Vec::new();
    for display in report.displays.known().into_iter().flatten() {
        found.extend(slow_refresh(display));
        found.extend(wrong_card(report, display));
    }
    found.extend(report.network.known().and_then(slow_cable));
    found.extend(report.memory.known().and_then(single_module));
    found.extend(
        report
            .drives
            .known()
            .into_iter()
            .flatten()
            .find_map(low_space),
    );
    if report.power.known().is_some_and(|power| !power.plugged_in) {
        found.push(Finding {
            id: "on-battery",
            title: "This PC runs on battery".into(),
            detail: "Windows and the graphics driver lower performance on battery.",
            normal: "Normal away from a charger. Plug in before you play or measure.",
            page: None,
        });
    }
    if report.security.memory_integrity.known() == Some(&true) {
        found.push(Finding {
            id: "memory-integrity",
            title: "Memory Integrity is on".into(),
            detail: "It blocks a class of attacks on Windows. Microsoft says it can affect game performance on some PCs.",
            normal: "Normal, and the safer choice. VIRO does not turn it off.",
            page: Some(Page::CoreIsolation),
        });
    }
    found
}

fn slow_refresh(display: &Display) -> Option<Finding> {
    // Displays list near-equal rates, such as 143 and 144, as separate modes.
    let is_slow = display.highest_refresh * 10 > display.refresh * 11;
    is_slow.then(|| Finding {
        id: "refresh-rate",
        title: format!(
            "{} runs at {} Hz and offers {} Hz",
            display.name, display.refresh, display.highest_refresh
        ),
        detail: "A higher refresh rate shows more of the frames your PC already draws.",
        normal: "Normal if you lowered it to save power, or if Windows changes it for you.",
        page: Some(Page::Display),
    })
}

/// A desktop display that is plugged into the motherboard.
fn wrong_card(report: &Report, display: &Display) -> Option<Finding> {
    // Laptops are often built this way.
    if report.power.known()?.battery_percent.is_some() {
        return None;
    }
    let cards = report.graphics.known()?;
    let used = cards.iter().find(|card| card.id == display.graphics)?;
    let best = cards.iter().max_by_key(|card| card.dedicated_bytes)?;
    let is_better =
        best.dedicated_bytes >= 2 * GB && best.dedicated_bytes > 2 * used.dedicated_bytes;
    is_better.then(|| Finding {
        id: "display-cable",
        title: format!("{} is not connected to the {}", display.name, best.name),
        detail: "The cable goes to the motherboard. Frames from the faster card are copied across, which costs performance.",
        normal: "Normal if every port on the graphics card is in use.",
        page: None,
    })
}

fn slow_cable(network: &Network) -> Option<Finding> {
    let is_slow = network.kind == NetworkKind::Wired
        && network.supports_gigabit
        && (1..1_000_000_000).contains(&network.bits_per_second);
    is_slow.then(|| Finding {
        id: "network-link",
        title: format!(
            "The network cable connects at {} Mbps",
            network.bits_per_second / 1_000_000
        ),
        detail: "Your network adapter supports 1,000 Mbps or more. A damaged or old cable is the usual cause.",
        normal: "Normal if your router or switch is limited to this speed.",
        page: None,
    })
}

fn single_module(memory: &Memory) -> Option<Finding> {
    let [module] = memory.modules.as_slice() else {
        return None;
    };
    (module.removable && memory.slots > 1).then(|| Finding {
        id: "one-module",
        title: "Only one memory module is installed".into(),
        detail: "Two matching modules let the processor read from both at once, which helps games.",
        normal: "Normal on PCs sold with a free slot for later.",
        page: None,
    })
}

fn low_space(drive: &Drive) -> Option<Finding> {
    // One decimal below 10 GB, as the rest of the page shows it.
    let decimals = usize::from(drive.free_bytes < 10 * GB);
    (drive.system && drive.free_bytes < 15 * GB).then(|| Finding {
        id: "low-space",
        title: format!(
            "Drive {} has {:.decimals$} GB free",
            drive.letter,
            drive.free_bytes as f64 / GB as f64
        ),
        detail: "Windows needs free space for updates and for memory it moves to disk.",
        normal: "Normal on PCs with very small drives.",
        page: Some(Page::Storage),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A desktop where nothing is worth a mention.
    fn healthy() -> Report {
        Report {
            windows: WindowsInfo {
                name: "Windows 11 Pro 25H2".into(),
                build: "26200.1".into(),
                started: 0,
            },
            board: Probe::Unknown("not read".into()),
            processor: Probe::Unknown("not read".into()),
            graphics: Probe::Known(vec![
                card(1, "Integrated", GB / 8),
                card(2, "Dedicated", 8 * GB),
            ]),
            displays: Probe::Known(vec![display(144, 144, 2)]),
            memory: Probe::Known(memory(2)),
            drives: Probe::Known(vec![drive(200 * GB)]),
            network: Probe::Known(wired(1_000_000_000)),
            power: Probe::Known(Power {
                plugged_in: true,
                battery_percent: None,
            }),
            security: Security {
                memory_integrity: Probe::Known(false),
                secure_boot: Probe::Known(true),
            },
        }
    }

    fn card(id: i64, name: &str, dedicated_bytes: u64) -> Graphics {
        Graphics {
            id,
            name: name.into(),
            dedicated_bytes,
            driver: None,
        }
    }

    fn display(refresh: u32, highest_refresh: u32, graphics: i64) -> Display {
        Display {
            name: "Monitor".into(),
            built_in: false,
            width: 1920,
            height: 1080,
            refresh,
            highest_refresh,
            graphics,
        }
    }

    fn memory(modules: usize) -> Memory {
        let module = Module {
            bytes: 8 * GB,
            kind: "DDR5".into(),
            removable: true,
            rated_speed: 5600,
            speed: 4800,
        };
        Memory {
            usable_bytes: 16 * GB,
            modules: vec![module; modules],
            slots: 2,
        }
    }

    fn drive(free_bytes: u64) -> Drive {
        Drive {
            letter: 'C',
            model: None,
            kind: DriveKind::Nvme,
            system: true,
            bytes: 500 * GB,
            free_bytes,
        }
    }

    fn wired(bits_per_second: u64) -> Network {
        Network {
            name: "Ethernet".into(),
            adapter: "Adapter".into(),
            kind: NetworkKind::Wired,
            bits_per_second,
            supports_gigabit: true,
        }
    }

    fn ids(report: &Report) -> Vec<&'static str> {
        findings(report).iter().map(|finding| finding.id).collect()
    }

    #[test]
    fn a_healthy_pc_has_no_findings() {
        assert!(ids(&healthy()).is_empty());
    }

    #[test]
    fn a_slow_refresh_rate_is_found_and_a_near_equal_one_is_not() {
        let mut report = healthy();
        report.displays = Probe::Known(vec![display(60, 144, 2)]);
        assert_eq!(ids(&report), ["refresh-rate"]);
        report.displays = Probe::Known(vec![display(144, 149, 2)]);
        assert!(ids(&report).is_empty());
    }

    #[test]
    fn a_display_on_the_wrong_card_is_found_except_on_laptops() {
        let mut report = healthy();
        report.displays = Probe::Known(vec![display(144, 144, 1)]);
        assert_eq!(ids(&report), ["display-cable"]);
        report.power = Probe::Known(Power {
            plugged_in: true,
            battery_percent: Some(80),
        });
        assert!(ids(&report).is_empty());
    }

    #[test]
    fn a_slow_cable_is_found_only_when_the_adapter_can_do_better() {
        let mut report = healthy();
        report.network = Probe::Known(wired(100_000_000));
        assert_eq!(ids(&report), ["network-link"]);
        report.network = Probe::Known(Network {
            supports_gigabit: false,
            ..wired(100_000_000)
        });
        assert!(ids(&report).is_empty());
        report.network = Probe::Known(Network {
            kind: NetworkKind::Wireless,
            ..wired(300_000_000)
        });
        assert!(ids(&report).is_empty());
    }

    #[test]
    fn one_module_is_found_unless_it_is_soldered() {
        let mut report = healthy();
        let mut memory = memory(1);
        report.memory = Probe::Known(memory.clone());
        assert_eq!(ids(&report), ["one-module"]);
        memory.modules[0].removable = false;
        report.memory = Probe::Known(memory);
        assert!(ids(&report).is_empty());
    }

    #[test]
    fn low_space_counts_only_on_the_windows_drive() {
        let mut report = healthy();
        report.drives = Probe::Known(vec![drive(5 * GB)]);
        assert_eq!(ids(&report), ["low-space"]);
        report.drives = Probe::Known(vec![Drive {
            system: false,
            ..drive(5 * GB)
        }]);
        assert!(ids(&report).is_empty());
    }

    #[test]
    fn battery_and_memory_integrity_are_reported() {
        let mut report = healthy();
        report.power = Probe::Known(Power {
            plugged_in: false,
            battery_percent: Some(50),
        });
        report.security.memory_integrity = Probe::Known(true);
        assert_eq!(ids(&report), ["on-battery", "memory-integrity"]);
    }
}
