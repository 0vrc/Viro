use super::{machine, machine_unset, registry, target, text, user, user_default};
use crate::resource::{Hive, Target, Value};
use crate::tweak::{Category, Choice, Evidence, Impact, Requirement, Restart, Risk, Tier, Tweak};

const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const END_TASK: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings";
const SEARCH: &str = r"Software\Microsoft\Windows\CurrentVersion\Search";
const THEME: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const WIDGETS: &str = r"SOFTWARE\Policies\Microsoft\Dsh";
const CLASSIC_MENU: &str =
    r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32";

const WINDOWS_11: &[Requirement] = &[Requirement::MinBuild(22000)];

const fn classic_menu(value: Value) -> Target {
    target(registry(Hive::CurrentUser, CLASSIC_MENU, ""), value, &[])
}

/// Interface entries share everything that is not listed here: they carry low
/// risk, have no effect on performance and are a matter of taste.
macro_rules! interface {
    ($($id:literal, $title:literal, $effect:literal, $detail:literal, $benefit:literal,
       $downside:literal, $evidence:expr, $requires:expr, $restart:ident, default $default:literal,
       [$($choice:literal $label:literal $targets:expr),+ $(,)?];)+) => {
        &[$(Tweak {
            id: $id,
            category: Category::Interface,
            title: $title,
            effect: $effect,
            detail: $detail,
            benefit: $benefit,
            downside: $downside,
            impact: Impact::None,
            tier: Tier::Optional,
            risk: Risk::Low,
            evidence: $evidence,
            requires: $requires,
            policy: &[],
            restart: Restart::$restart,
            choices: &[$(Choice { id: $choice, label: $label, targets: &$targets }),+],
            windows_default: $default,
            recommended: None,
        }),+]
    };
}

pub static TWEAKS: &[Tweak] = interface![
    "interface.file-extensions",
        "File name extensions",
        "Shows or hides endings such as .exe and .txt in File Explorer.",
        "Windows hides the endings of known file types by default.",
        "You can tell a real document from a program that only looks like one.",
        "Renaming a file can change its ending by accident.",
        Evidence::WindowsSetting("File Explorer, View, Show, File name extensions"),
        &[], Explorer, default "hide",
        ["hide" "Hide" [user_default(ADVANCED, "HideFileExt", 1)],
         "show" "Show" [user(ADVANCED, "HideFileExt", 0)]];

    "interface.hidden-files",
        "Hidden files",
        "Shows or hides hidden files and folders in File Explorer.",
        "Protected system files stay hidden either way.",
        "You can reach folders such as AppData without typing their path.",
        "More clutter, and some hidden files should not be deleted.",
        Evidence::WindowsSetting("File Explorer, View, Show, Hidden items"),
        &[], Explorer, default "hide",
        ["hide" "Hide" [user_default(ADVANCED, "Hidden", 2)],
         "show" "Show" [user(ADVANCED, "Hidden", 1)]];

    "interface.explorer-start",
        "File Explorer opens to",
        "Chooses what File Explorer shows first.",
        "Home lists recent and pinned files. This PC lists drives.",
        "Opens where you usually begin.",
        "Recent files are one click further away with This PC.",
        Evidence::WindowsSetting("File Explorer, Options, General, Open File Explorer to"),
        &[], None, default "home",
        ["home" "Home" [user_default(ADVANCED, "LaunchTo", 2)],
         "this-pc" "This PC" [user(ADVANCED, "LaunchTo", 1)]];

    "interface.context-menu",
        "Right-click menu",
        "Chooses between the Windows 11 right-click menu and the full classic one.",
        "The classic menu returns because Windows no longer finds the new one for your account. This is a workaround and not a Windows setting.",
        "Every command is visible without Show more options.",
        "A future Windows update can stop this from working.",
        Evidence::Documented("https://learn.microsoft.com/en-us/answers/questions/2287432/(article)-restore-old-right-click-context-menu-in"),
        WINDOWS_11, Explorer, default "modern",
        ["modern" "Windows 11" [classic_menu(Value::Absent)],
         "classic" "Classic" [classic_menu(Value::Text(text("")))]];

    "interface.taskbar-alignment",
        "Taskbar alignment",
        "Places Start and taskbar icons on the left or in the centre.",
        "The Windows 11 default is the centre.",
        "Start stays in the same corner however many apps are open.",
        "None beyond personal taste.",
        Evidence::WindowsSetting("Settings, Personalization, Taskbar, Taskbar behaviors"),
        WINDOWS_11, None, default "center",
        ["left" "Left" [user(ADVANCED, "TaskbarAl", 0)],
         "center" "Centre" [user_default(ADVANCED, "TaskbarAl", 1)]];

    "interface.taskbar-search",
        "Taskbar search",
        "Chooses how much room search takes on the taskbar.",
        "Search still opens when you press the Windows key and type.",
        "More room for open apps.",
        "No visible search button when hidden.",
        Evidence::WindowsSetting("Settings, Personalization, Taskbar, Search"),
        WINDOWS_11, None, default "box",
        ["hidden" "Hidden" [user(SEARCH, "SearchboxTaskbarMode", 0)],
         "icon" "Icon" [user(SEARCH, "SearchboxTaskbarMode", 1)],
         "box" "Box" [user_default(SEARCH, "SearchboxTaskbarMode", 2)]];

    "interface.task-view",
        "Task View button",
        "Shows or hides the Task View button on the taskbar.",
        "The Windows key and Tab still open Task View.",
        "One less icon on the taskbar.",
        "No visible button for virtual desktops.",
        Evidence::WindowsSetting("Settings, Personalization, Taskbar, Task view"),
        &[], None, default "show",
        ["hide" "Hide" [user(ADVANCED, "ShowTaskViewButton", 0)],
         "show" "Show" [user_default(ADVANCED, "ShowTaskViewButton", 1)]];

    "interface.widgets",
        "Widgets",
        "Turns the Widgets board and its taskbar button on or off for this PC.",
        "Uses the Widgets policy, so Windows Settings shows it as managed.",
        "Widgets and its background web processes no longer run.",
        "No weather or news on the taskbar, for every account on this PC.",
        Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-newsandinterests"),
        WINDOWS_11, Explorer, default "on",
        ["off" "Off" [machine(WIDGETS, "AllowNewsAndInterests", 0)],
         "on" "On" [machine_unset(WIDGETS, "AllowNewsAndInterests")]];

    "interface.transparency",
        "Transparency effects",
        "Turns the see-through look of the taskbar, Start and windows on or off.",
        "Games in full screen do not draw these effects.",
        "Slightly less graphics work on the desktop, and clearer text.",
        "Windows looks flatter.",
        Evidence::WindowsSetting("Settings, Personalization, Colors, Transparency effects"),
        &[], None, default "on",
        ["off" "Off" [user(THEME, "EnableTransparency", 0)],
         "on" "On" [user_default(THEME, "EnableTransparency", 1)]];

    "interface.end-task",
        "End task on the taskbar",
        "Adds End task to the menu when you right-click an app on the taskbar.",
        "It closes a frozen game or app without opening Task Manager.",
        "A faster way out of a frozen game.",
        "Unsaved work in that app is lost.",
        Evidence::WindowsSetting("Settings, System, For developers, End Task"),
        &[Requirement::MinBuild(22631)], None, default "off",
        ["off" "Off" [user_default(END_TASK, "TaskbarEndTask", 0)],
         "on" "On" [user(END_TASK, "TaskbarEndTask", 1)]];

    "interface.snap-layouts",
        "Snap layouts on hover",
        "Controls the layout menu that appears over a window's maximize button.",
        "Dragging windows to the edges still works.",
        "No pop-up when you reach for maximize.",
        "You need the Windows key and Z to see the layouts.",
        Evidence::WindowsSetting("Settings, System, Multitasking, Snap windows"),
        WINDOWS_11, None, default "on",
        ["off" "Off" [user(ADVANCED, "EnableSnapAssistFlyout", 0)],
         "on" "On" [user_default(ADVANCED, "EnableSnapAssistFlyout", 1)]];
];
