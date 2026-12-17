use super::{
    ABSENT, WINUTIL, machine, machine_default, machine_unset, target, text, user, user_default,
};
use crate::resource::{Hive, Resource, Target, Value};
use crate::tweak::{Category, Choice, Evidence, Impact, Requirement, Restart, Risk, Tier, Tweak};

const GAME_BAR: &str = r"Software\Microsoft\GameBar";
const GAME_DVR: &str = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
const GAME_STORE: &str = r"System\GameConfigStore";
const GRAPHICS: &str = r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers";

/// One entry of the string behind Settings, System, Display, Graphics.
const fn graphics(field: &'static str, value: Value, also: &'static [Value]) -> Target {
    target(
        Resource::RegistryField {
            hive: Hive::CurrentUser,
            key: text(r"Software\Microsoft\DirectX\UserGpuPreferences"),
            name: text("DirectXUserGlobalSettings"),
            field: text(field),
        },
        value,
        also,
    )
}

const OFF: Value = Value::Text(text("0"));
const ON: Value = Value::Text(text("1"));

pub static TWEAKS: &[Tweak] = &[
    Tweak {
        id: "gaming.game-mode",
        category: Category::Gaming,
        title: "Game Mode",
        effect: "Lets Windows favour the game you are playing over background work.",
        detail: "While a game is in front, Windows holds back driver installs, restart prompts and some background work. Windows turns this on by default.",
        benefit: "Steadier frame times when something else is busy. Little change on an idle PC.",
        downside: "Background work such as streaming or rendering can slow down while you play.",
        impact: Impact::Fps,
        tier: Tier::Recommended,
        risk: Risk::Low,
        evidence: Evidence::WindowsSetting("Settings, Gaming, Game Mode"),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[user(GAME_BAR, "AutoGameModeEnabled", 0)],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[user_default(GAME_BAR, "AutoGameModeEnabled", 1)],
            },
        ],
        windows_default: "on",
        recommended: Some("on"),
    },
    Tweak {
        id: "gaming.game-recording",
        category: Category::Gaming,
        title: "Game Bar recording",
        effect: "Controls whether Game Bar can record clips and take screenshots.",
        detail: "Turns off the capture part of Game Bar. Recording tools from NVIDIA, AMD or OBS are not affected.",
        benefit: "Removes the recorder's cost in games if it was running.",
        downside: "Game Bar can no longer record or take screenshots.",
        impact: Impact::Fps,
        tier: Tier::Recommended,
        risk: Risk::Low,
        evidence: Evidence::WindowsSetting("Settings, Gaming, Captures, Record what happened"),
        requires: &[],
        policy: &[Resource::Registry {
            hive: Hive::LocalMachine,
            key: text(r"SOFTWARE\Policies\Microsoft\Windows\GameDVR"),
            name: text("AllowGameDVR"),
        }],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[
                    user(GAME_DVR, "AppCaptureEnabled", 0),
                    user(GAME_STORE, "GameDVR_Enabled", 0),
                ],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[
                    user_default(GAME_DVR, "AppCaptureEnabled", 1),
                    user_default(GAME_STORE, "GameDVR_Enabled", 1),
                ],
            },
        ],
        windows_default: "on",
        recommended: Some("off"),
    },
    Tweak {
        id: "gaming.windowed-games",
        category: Category::Gaming,
        title: "Optimizations for windowed games",
        effect: "Gives DirectX 10 and 11 games in a window the faster path that full screen uses.",
        detail: "Moves older windowed and borderless games to the modern flip presentation model.",
        benefit: "Lower latency in windowed DirectX 10 and 11 games. DirectX 12 games already work this way.",
        downside: "A few older games can show visual glitches. Turn it off for those games in Windows Settings.",
        impact: Impact::Latency,
        tier: Tier::Recommended,
        risk: Risk::Low,
        evidence: Evidence::WindowsSetting(
            "Settings, System, Display, Graphics, Optimizations for windowed games",
        ),
        requires: &[Requirement::MinBuild(22000)],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[graphics("SwapEffectUpgradeEnable", OFF, &[])],
            },
            Choice {
                id: "windows",
                label: "Windows decides",
                targets: &[graphics("SwapEffectUpgradeEnable", Value::Absent, &[])],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[graphics("SwapEffectUpgradeEnable", ON, &[])],
            },
        ],
        windows_default: "windows",
        recommended: Some("on"),
    },
    Tweak {
        id: "gaming.variable-refresh",
        category: Category::Gaming,
        title: "Variable refresh rate",
        effect: "Lets full-screen DirectX 11 games that lack support use a G-Sync or FreeSync display.",
        detail: "Adds variable refresh to games that do not offer it themselves. It does nothing on a display without G-Sync, FreeSync or Adaptive-Sync.",
        benefit: "Less tearing and stutter on a supported display.",
        downside: "Some games or displays can flicker.",
        impact: Impact::Latency,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::WindowsSetting(
            "Settings, System, Display, Graphics, Variable refresh rate",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[graphics("VRROptimizeEnable", OFF, ABSENT)],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[graphics("VRROptimizeEnable", ON, &[])],
            },
        ],
        windows_default: "off",
        recommended: None,
    },
    Tweak {
        id: "gaming.auto-hdr",
        category: Category::Gaming,
        title: "Auto HDR",
        effect: "Adds HDR to DirectX 11 and 12 games made for standard displays.",
        detail: "It does nothing unless the display supports HDR and HDR is on.",
        benefit: "Brighter highlights and more colour on an HDR display.",
        downside: "A small graphics cost, and some games look wrong with it.",
        impact: Impact::None,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::WindowsSetting("Settings, System, Display, Graphics, Auto HDR"),
        requires: &[Requirement::MinBuild(22000)],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[graphics("AutoHDREnable", OFF, ABSENT)],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[graphics("AutoHDREnable", ON, &[])],
            },
        ],
        windows_default: "off",
        recommended: None,
    },
    Tweak {
        id: "gaming.gpu-scheduling",
        category: Category::Gaming,
        title: "Hardware-accelerated GPU scheduling",
        effect: "Moves the job of queuing graphics work from the processor to the graphics card.",
        detail: "The driver chooses the default. NVIDIA frame generation needs this on.",
        benefit: "Can lower latency when the processor is the limit. Results differ between games.",
        downside: "Uses a little more video memory. A few older drivers were less stable with it.",
        impact: Impact::Latency,
        tier: Tier::Optional,
        risk: Risk::Moderate,
        evidence: Evidence::WindowsSetting(
            "Settings, System, Display, Graphics, Hardware-accelerated GPU scheduling",
        ),
        requires: &[Requirement::GpuScheduling],
        policy: &[],
        restart: Restart::Reboot,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[machine(GRAPHICS, "HwSchMode", 1)],
            },
            Choice {
                id: "driver",
                label: "Driver decides",
                targets: &[machine_unset(GRAPHICS, "HwSchMode")],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[machine(GRAPHICS, "HwSchMode", 2)],
            },
        ],
        windows_default: "driver",
        recommended: None,
    },
    Tweak {
        id: "gaming.controller-button",
        category: Category::Gaming,
        title: "Controller button opens Game Bar",
        effect: "Controls whether the Xbox button on a controller opens Game Bar.",
        detail: "Useful to turn off when Steam or a game uses the same button.",
        benefit: "Stops Game Bar from opening over a game by accident.",
        downside: "You need the keyboard, Windows key and G, to open Game Bar.",
        impact: Impact::None,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::WindowsSetting("Settings, Gaming, Game Bar"),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[user(GAME_BAR, "UseNexusForGameBarEnabled", 0)],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[user_default(GAME_BAR, "UseNexusForGameBarEnabled", 1)],
            },
        ],
        windows_default: "on",
        recommended: None,
    },
];

const DWM: &str = r"SOFTWARE\Microsoft\Windows\Dwm";

pub static MORE: &[Tweak] = tweaks![
    "gaming.overlays", Gaming,
        "Multiplane overlay",
        "Stops Windows from handing windows directly to the graphics card as layers.",
        "Changes OverlayTestMode. Try this only if the screen flickers or stutters with a video or a chat beside your game.",
        "Can stop flicker and black flashes with some drivers.",
        "Games in a window can gain latency, because Windows must combine every picture itself.",
        Latency Advanced Moderate, Evidence::Community(WINUTIL),
        &[], Reboot, default "on", None,
        ["off" "Off" [machine(DWM, "OverlayTestMode", 5)],
         "on" "On" [machine_unset(DWM, "OverlayTestMode")]];

    "gaming.driver-timeout", Gaming,
        "Graphics driver timeout",
        "Gives the graphics card more time before Windows restarts its driver.",
        "Changes TdrDelay from 2 to 8 seconds. Microsoft documents it for testing, so use it only against this one error.",
        "Can stop the error that the display driver stopped responding during heavy work.",
        "A graphics card that really hangs freezes the screen for longer.",
        None Advanced Moderate, Evidence::Documented("https://learn.microsoft.com/en-us/windows-hardware/drivers/display/tdr-registry-keys"),
        &[], Reboot, default "windows", None,
        ["windows" "2 seconds" [machine_default(GRAPHICS, "TdrDelay", 2)],
         "longer" "8 seconds" [machine(GRAPHICS, "TdrDelay", 8)]];
];
