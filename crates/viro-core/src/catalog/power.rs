use super::{machine, machine_unset, power, target};
use crate::resource::{Resource, Target, Value};
use crate::tweak::{Category, Choice, Evidence, Impact, Requirement, Restart, Risk, Tier, Tweak};

const BALANCED: u128 = 0x381b4222_f694_41f0_9685_ff5bb260df2e;
const HIGH_PERFORMANCE: u128 = 0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c;

const PROCESSOR: u128 = 0x54533251_82be_4824_96c1_47b60b740d00;
const PARKING: u128 = 0x0cc5b647_c1df_4637_891a_dec35c318583;
const ENERGY_PREFERENCE: u128 = 0x36687f9e_e3a5_4dbf_b1dc_15eb381c6863;
const BOOST: u128 = 0xbe337238_0d82_4146_a960_4f3749d470c7;
const MINIMUM_STATE: u128 = 0x893dee8e_2bef_41e0_89c6_b55d0929964c;
const PCI: u128 = 0x501a4d13_42af_4429_9fd1_a8218c268e20;
const LINK_STATE: u128 = 0xee12f906_d277_404b_b6da_e5fa1a576df5;
const USB: u128 = 0x2a737441_1930_4402_8d77_b2bebba308a3;
const USB_SUSPEND: u128 = 0x48e6b7a6_50f5_4782_a5d4_53bb8f07e226;

const THROTTLING: &str = r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling";
const SESSION_POWER: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Power";

const BEST_PERFORMANCE: u128 = 0xded574b5_45a0_4f42_8737_46345c09c238;
const BEST_EFFICIENCY: u128 = 0x961cc777_2547_4f9d_8174_7d86181b8a7a;

const fn mode(mode: u128) -> Target {
    target(Resource::PowerMode, Value::Plan(mode), &[])
}

const fn plan(plan: u128) -> Target {
    target(Resource::PowerPlan, Value::Plan(plan), &[])
}

pub static TWEAKS: &[Tweak] = &[
    Tweak {
        id: "power.plan",
        category: Category::Power,
        title: "Power plan",
        effect: "Chooses the Windows power plan.",
        detail: "High performance keeps the processor at a high clock and stops parking its cores. Many newer PCs only include Balanced.",
        benefit: "Can smooth frame times on a desktop. Modern processors already boost quickly on Balanced.",
        downside: "More power, heat and fan noise, even when idle.",
        impact: Impact::Fps,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::WindowsSetting("Control Panel, Power Options"),
        requires: &[
            Requirement::Desktop,
            Requirement::PowerPlan(HIGH_PERFORMANCE),
        ],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "balanced",
                label: "Balanced",
                targets: &[plan(BALANCED)],
            },
            Choice {
                id: "high",
                label: "High performance",
                targets: &[plan(HIGH_PERFORMANCE)],
            },
        ],
        windows_default: "balanced",
        recommended: None,
    },
    Tweak {
        id: "power.mode",
        category: Category::Power,
        title: "Power mode while plugged in",
        effect: "Chooses how strongly Windows favours speed over saving energy.",
        detail: "The same choice as Settings, System, Power. It works on top of the power plan and does not change battery use.",
        benefit: "Higher sustained clocks, mostly on laptops.",
        downside: "More heat and fan noise while plugged in.",
        impact: Impact::Fps,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows/win32/api/powrprof/nf-powrprof-powersetuserconfiguredacpowermode",
        ),
        requires: &[Requirement::MinBuild(22000)],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "efficiency",
                label: "Efficiency",
                targets: &[mode(BEST_EFFICIENCY)],
            },
            Choice {
                id: "balanced",
                label: "Balanced",
                targets: &[mode(0)],
            },
            Choice {
                id: "performance",
                label: "Performance",
                targets: &[mode(BEST_PERFORMANCE)],
            },
        ],
        windows_default: "balanced",
        recommended: None,
    },
    Tweak {
        id: "power.core-parking",
        category: Category::Power,
        title: "Core parking while plugged in",
        effect: "Keeps processor cores awake instead of letting idle ones sleep.",
        detail: "Sets the minimum share of unparked cores to 100% in the current power plan. On processors with two kinds of core, this covers the efficient ones.",
        benefit: "Can reduce small stutters when a game suddenly needs more cores.",
        downside: "More power and heat, which can lower the top speed of the busiest cores.",
        impact: Impact::Fps,
        tier: Tier::Advanced,
        risk: Risk::Moderate,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/static-configuration-options-for-core-parking",
        ),
        requires: &[Requirement::NoParkingDependentCpu],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "default",
                label: "Plan default",
                targets: &[power(PROCESSOR, PARKING, Value::SystemDefault)],
            },
            Choice {
                id: "off",
                label: "Never park",
                targets: &[power(PROCESSOR, PARKING, Value::Number(100))],
            },
        ],
        windows_default: "default",
        recommended: None,
    },
    Tweak {
        id: "power.energy-preference",
        category: Category::Power,
        title: "Processor energy preference while plugged in",
        effect: "Tells the processor to favour speed over saving energy.",
        detail: "Sets the energy performance preference hint to 0 in the current power plan. The processor still decides its own clock speed.",
        benefit: "The processor raises its clock sooner.",
        downside: "More power and heat during light use.",
        impact: Impact::Latency,
        tier: Tier::Advanced,
        risk: Risk::Low,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/options-for-perf-state-engine-perfenergypreference",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "default",
                label: "Plan default",
                targets: &[power(PROCESSOR, ENERGY_PREFERENCE, Value::SystemDefault)],
            },
            Choice {
                id: "speed",
                label: "Favour speed",
                targets: &[power(PROCESSOR, ENERGY_PREFERENCE, Value::Number(0))],
            },
        ],
        windows_default: "default",
        recommended: None,
    },
    Tweak {
        id: "power.minimum-state",
        category: Category::Power,
        title: "Minimum processor speed while plugged in",
        effect: "Stops the processor from lowering its clock when it is idle.",
        detail: "Sets the minimum processor state to 100% in the current power plan.",
        benefit: "Can remove a short delay when a light game suddenly needs speed.",
        downside: "More power, heat and noise at all times. Little gain on recent processors.",
        impact: Impact::Latency,
        tier: Tier::Advanced,
        risk: Risk::Low,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/options-for-perf-state-engine-minperformance",
        ),
        requires: &[Requirement::Desktop],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "default",
                label: "Plan default",
                targets: &[power(PROCESSOR, MINIMUM_STATE, Value::SystemDefault)],
            },
            Choice {
                id: "full",
                label: "Always full speed",
                targets: &[power(PROCESSOR, MINIMUM_STATE, Value::Number(100))],
            },
        ],
        windows_default: "default",
        recommended: None,
    },
    Tweak {
        id: "power.boost",
        category: Category::Power,
        title: "Processor boost while plugged in",
        effect: "Turns the processor's boost clock off, for a cooler and quieter PC.",
        detail: "Boost raises the clock above the base speed for short periods. Turning it off lowers performance on purpose.",
        benefit: "Much less heat and noise on laptops that overheat.",
        downside: "Lower FPS in most games.",
        impact: Impact::None,
        tier: Tier::Advanced,
        risk: Risk::Low,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/options-for-perf-state-engine-perfboostmode",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[power(PROCESSOR, BOOST, Value::Number(0))],
            },
            Choice {
                id: "default",
                label: "Plan default",
                targets: &[power(PROCESSOR, BOOST, Value::SystemDefault)],
            },
        ],
        windows_default: "default",
        recommended: None,
    },
    Tweak {
        id: "power.throttling",
        category: Category::Power,
        title: "Power throttling",
        effect: "Stops Windows from slowing down background programs to save energy.",
        detail: "Windows runs background programs at an efficient speed. This policy turns that off for every program.",
        benefit: "Helps background work such as streaming or rendering. Games in front are not throttled.",
        downside: "More power use. On processors with two kinds of core, background work can take faster cores from a game.",
        impact: Impact::Background,
        tier: Tier::Advanced,
        risk: Risk::Moderate,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-power",
        ),
        requires: &[Requirement::Desktop],
        policy: &[],
        restart: Restart::Reboot,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[machine(THROTTLING, "PowerThrottlingOff", 1)],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[machine_unset(THROTTLING, "PowerThrottlingOff")],
            },
        ],
        windows_default: "on",
        recommended: None,
    },
    Tweak {
        id: "power.pci-express",
        category: Category::Power,
        title: "PCI Express power saving while plugged in",
        effect: "Keeps the link to the graphics card and drives fully awake.",
        detail: "Turns off link state power management in the current power plan.",
        benefit: "Avoids a tiny wake-up delay, and can fix some device dropouts.",
        downside: "Slightly more power when idle.",
        impact: Impact::Latency,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/pci-express-settings-link-state-power-management",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[power(PCI, LINK_STATE, Value::Number(0))],
            },
            Choice {
                id: "default",
                label: "Plan default",
                targets: &[power(PCI, LINK_STATE, Value::SystemDefault)],
            },
        ],
        windows_default: "default",
        recommended: None,
    },
    Tweak {
        id: "power.usb-suspend",
        category: Category::Power,
        title: "USB selective suspend while plugged in",
        effect: "Stops Windows from putting idle USB devices to sleep.",
        detail: "Turns off selective suspend in the current power plan.",
        benefit: "Can fix a mouse, headset or controller that drops out or wakes slowly.",
        downside: "Slightly more power when idle. No gain if your devices already work well.",
        impact: Impact::Latency,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/usb-selective-suspend",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[power(USB, USB_SUSPEND, Value::Number(0))],
            },
            Choice {
                id: "default",
                label: "Plan default",
                targets: &[power(USB, USB_SUSPEND, Value::SystemDefault)],
            },
        ],
        windows_default: "default",
        recommended: None,
    },
    Tweak {
        id: "power.fast-startup",
        category: Category::Power,
        title: "Fast startup",
        effect: "Controls whether Shut down saves part of Windows to disk for a quicker start.",
        detail: "With fast startup on, only Restart gives Windows and its drivers a completely fresh start.",
        benefit: "Turning it off gives a clean start every time, which can clear driver problems.",
        downside: "The PC takes a little longer to start.",
        impact: Impact::None,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::WindowsSetting(
            "Control Panel, Power Options, Choose what the power buttons do",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[machine(SESSION_POWER, "HiberbootEnabled", 0)],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[machine(SESSION_POWER, "HiberbootEnabled", 1)],
            },
        ],
        windows_default: "on",
        recommended: None,
    },
];

const DISK: u128 = 0x0012ee47_9041_4b5d_9b77_535fba8b1442;
const DISK_TIMEOUT: u128 = 0x6738e2c4_e8a5_4a42_b16a_e040e769756e;
const SATA_LINK: u128 = 0x0b2d69d7_a2a1_449c_9680_f91c70521c60;
const SLEEP: u128 = 0x238c9fa8_0aad_41ed_83f4_97be242c8f20;
const WAKE_TIMERS: u128 = 0xbd3b718a_0680_4d9d_8ab2_e1d2b4ac806d;

const fn hibernation(on: bool) -> Target {
    target(Resource::Hibernation, Value::Flag(on), &[])
}

pub static MORE: &[Tweak] = tweaks![
    "power.disk-timeout", Power,
        "Hard disk sleep",
        "Stops hard disks from switching off while the PC is in use and plugged in.",
        "Solid state drives have no motor, so nothing changes for them.",
        "No pause of several seconds when a game reads from a sleeping hard disk.",
        "A hard disk uses more power and makes noise all the time.",
        Latency Optional Low, Evidence::WindowsSetting("Control Panel, Power Options, Advanced settings, Hard disk"),
        &[], None, default "default", None,
        ["never" "Never sleep" [power(DISK, DISK_TIMEOUT, Value::Number(0))],
         "default" "Plan default" [power(DISK, DISK_TIMEOUT, Value::SystemDefault)]];

    "power.sata-link", Power,
        "SATA link power saving",
        "Keeps the link to SATA drives at full power while plugged in.",
        "Windows hides this setting. NVMe drives do not use it.",
        "SATA drives answer without waking the link first.",
        "Slightly more power use.",
        Latency Advanced Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/disk-settings"),
        &[], None, default "default", None,
        ["off" "Off" [power(DISK, SATA_LINK, Value::Number(0))],
         "default" "Plan default" [power(DISK, SATA_LINK, Value::SystemDefault)]];

    "power.wake-timers", Power,
        "Wake timers",
        "Stops scheduled tasks from waking the PC while plugged in.",
        "Windows Update uses wake timers to install updates at night.",
        "The PC stays asleep until you wake it.",
        "Updates and backups wait until you use the PC again.",
        None Optional Low, Evidence::WindowsSetting("Control Panel, Power Options, Advanced settings, Sleep, Allow wake timers"),
        &[], None, default "default", None,
        ["off" "Off" [power(SLEEP, WAKE_TIMERS, Value::Number(0))],
         "default" "Plan default" [power(SLEEP, WAKE_TIMERS, Value::SystemDefault)]];

    "power.hibernation", Power,
        "Hibernation",
        "Turns hibernation and its file on drive C on or off.",
        "The file hiberfil.sys takes a large share of your memory size in disk space. Fast startup needs it too.",
        "Frees several gigabytes on drive C.",
        "No hibernate and no fast startup. A laptop that runs empty while asleep loses unsaved work.",
        None Advanced Moderate, Evidence::Documented("https://learn.microsoft.com/en-us/troubleshoot/windows-client/setup-upgrade-and-drivers/disable-and-re-enable-hibernation"),
        &[], None, default "on", None,
        ["off" "Off" [hibernation(false)],
         "on" "On" [hibernation(true)]];
];
