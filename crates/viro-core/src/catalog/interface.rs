use super::{
    WINUTIL, machine, machine_unset, registry, target, text, user, user_default, user_unset,
};
use crate::resource::{Hive, Target, Value};
use crate::tweak::{Evidence, Requirement, Tweak};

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

const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";
const ACCESSIBILITY: &str = r"Control Panel\Accessibility";
const GALLERY: &str = r"Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}";
const HOME: &str = r"Software\Classes\CLSID\{f874310e-b6b7-47dc-bc84-b9e6b38f5903}";
const ALL_FOLDERS: &str =
    r"Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\Bags\AllFolders\Shell";
const POLICY_SYSTEM: &str = r"SOFTWARE\Policies\Microsoft\Windows\System";
const POLICY_EXPLORER: &str = r"SOFTWARE\Policies\Microsoft\Windows\Explorer";

pub static TWEAKS: &[Tweak] = tweaks![
    "interface.file-extensions", Interface,
        "File name extensions",
        "Shows or hides endings such as .exe and .txt in File Explorer.",
        "Windows hides the endings of known file types by default.",
        "You can tell a real document from a program that only looks like one.",
        "Renaming a file can change its ending by accident.",
        None Optional Low, Evidence::WindowsSetting("File Explorer, View, Show, File name extensions"),
        &[], Explorer, default "hide", None,
        ["hide" "Hide" [user_default(ADVANCED, "HideFileExt", 1)],
         "show" "Show" [user(ADVANCED, "HideFileExt", 0)]];

    "interface.hidden-files", Interface,
        "Hidden files",
        "Shows or hides hidden files and folders in File Explorer.",
        "Protected system files stay hidden either way.",
        "You can reach folders such as AppData without typing their path.",
        "More clutter, and some hidden files should not be deleted.",
        None Optional Low, Evidence::WindowsSetting("File Explorer, View, Show, Hidden items"),
        &[], Explorer, default "hide", None,
        ["hide" "Hide" [user_default(ADVANCED, "Hidden", 2)],
         "show" "Show" [user(ADVANCED, "Hidden", 1)]];

    "interface.explorer-start", Interface,
        "File Explorer opens to",
        "Chooses what File Explorer shows first.",
        "Home lists recent and pinned files. This PC lists drives.",
        "Opens where you usually begin.",
        "Recent files are one click further away with This PC.",
        None Optional Low, Evidence::WindowsSetting("File Explorer, Options, General, Open File Explorer to"),
        &[], None, default "home", None,
        ["home" "Home" [user_default(ADVANCED, "LaunchTo", 2)],
         "this-pc" "This PC" [user(ADVANCED, "LaunchTo", 1)]];

    "interface.context-menu", Interface,
        "Right-click menu",
        "Chooses between the Windows 11 right-click menu and the full classic one.",
        "The classic menu returns because Windows no longer finds the new one for your account. This is a workaround and not a Windows setting.",
        "Every command is visible without Show more options.",
        "A future Windows update can stop this from working.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/answers/questions/2287432/(article)-restore-old-right-click-context-menu-in"),
        WINDOWS_11, Explorer, default "modern", None,
        ["modern" "Windows 11" [classic_menu(Value::Absent)],
         "classic" "Classic" [classic_menu(Value::Text(text("")))]];

    "interface.taskbar-alignment", Interface,
        "Taskbar alignment",
        "Places Start and taskbar icons on the left or in the centre.",
        "The Windows 11 default is the centre.",
        "Start stays in the same corner however many apps are open.",
        "None beyond personal taste.",
        None Optional Low, Evidence::WindowsSetting("Settings, Personalization, Taskbar, Taskbar behaviors"),
        WINDOWS_11, None, default "center", None,
        ["left" "Left" [user(ADVANCED, "TaskbarAl", 0)],
         "center" "Centre" [user_default(ADVANCED, "TaskbarAl", 1)]];

    "interface.taskbar-search", Interface,
        "Taskbar search",
        "Chooses how much room search takes on the taskbar.",
        "Search still opens when you press the Windows key and type.",
        "More room for open apps.",
        "No visible search button when hidden.",
        None Optional Low, Evidence::WindowsSetting("Settings, Personalization, Taskbar, Search"),
        WINDOWS_11, None, default "box", None,
        ["hidden" "Hidden" [user(SEARCH, "SearchboxTaskbarMode", 0)],
         "icon" "Icon" [user(SEARCH, "SearchboxTaskbarMode", 1)],
         "box" "Box" [user_default(SEARCH, "SearchboxTaskbarMode", 2)]];

    "interface.task-view", Interface,
        "Task View button",
        "Shows or hides the Task View button on the taskbar.",
        "The Windows key and Tab still open Task View.",
        "One less icon on the taskbar.",
        "No visible button for virtual desktops.",
        None Optional Low, Evidence::WindowsSetting("Settings, Personalization, Taskbar, Task view"),
        &[], None, default "show", None,
        ["hide" "Hide" [user(ADVANCED, "ShowTaskViewButton", 0)],
         "show" "Show" [user_default(ADVANCED, "ShowTaskViewButton", 1)]];

    "interface.widgets", Interface,
        "Widgets",
        "Turns the Widgets board and its taskbar button on or off for this PC.",
        "Uses the Widgets policy, so Windows Settings shows it as managed.",
        "Widgets and its background web processes no longer run.",
        "No weather or news on the taskbar, for every account on this PC.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-newsandinterests"),
        WINDOWS_11, Explorer, default "on", None,
        ["off" "Off" [machine(WIDGETS, "AllowNewsAndInterests", 0)],
         "on" "On" [machine_unset(WIDGETS, "AllowNewsAndInterests")]];

    "interface.transparency", Interface,
        "Transparency effects",
        "Turns the see-through look of the taskbar, Start and windows on or off.",
        "Games in full screen do not draw these effects.",
        "Slightly less graphics work on the desktop, and clearer text.",
        "Windows looks flatter.",
        None Optional Low, Evidence::WindowsSetting("Settings, Personalization, Colors, Transparency effects"),
        &[], None, default "on", None,
        ["off" "Off" [user(THEME, "EnableTransparency", 0)],
         "on" "On" [user_default(THEME, "EnableTransparency", 1)]];

    "interface.end-task", Interface,
        "End task on the taskbar",
        "Adds End task to the menu when you right-click an app on the taskbar.",
        "It closes a frozen game or app without opening Task Manager.",
        "A faster way out of a frozen game.",
        "Unsaved work in that app is lost.",
        None Optional Low, Evidence::WindowsSetting("Settings, System, For developers, End Task"),
        &[Requirement::MinBuild(22631)], None, default "off", None,
        ["off" "Off" [user_default(END_TASK, "TaskbarEndTask", 0)],
         "on" "On" [user(END_TASK, "TaskbarEndTask", 1)]];

    "interface.snap-layouts", Interface,
        "Snap layouts on hover",
        "Controls the layout menu that appears over a window's maximize button.",
        "Dragging windows to the edges still works.",
        "No pop-up when you reach for maximize.",
        "You need the Windows key and Z to see the layouts.",
        None Optional Low, Evidence::WindowsSetting("Settings, System, Multitasking, Snap windows"),
        WINDOWS_11, None, default "on", None,
        ["off" "Off" [user(ADVANCED, "EnableSnapAssistFlyout", 0)],
         "on" "On" [user_default(ADVANCED, "EnableSnapAssistFlyout", 1)]];

    "interface.dark-mode", Interface,
        "Windows colour mode",
        "Chooses light or dark for the taskbar, Start and apps that follow Windows.",
        "Sets both halves of the Windows setting, the one for Windows and the one for apps.",
        "Less glare at night, and less power on OLED screens.",
        "Some older apps stay light.",
        None Optional Low, Evidence::WindowsSetting("Settings, Personalization, Colors, Choose your mode"),
        &[], None, default "light", None,
        ["light" "Light" [user_default(THEME, "AppsUseLightTheme", 1), user_default(THEME, "SystemUsesLightTheme", 1)],
         "dark" "Dark" [user(THEME, "AppsUseLightTheme", 0), user(THEME, "SystemUsesLightTheme", 0)]];

    "interface.start-layout", Interface,
        "Start menu layout",
        "Chooses how Start divides its space between pinned apps and recommendations.",
        "Newer Start menus that show every app on one page can ignore this.",
        "More pins adds a row for your own apps.",
        "Fewer recent files in Start.",
        None Optional Low, Evidence::WindowsSetting("Settings, Personalization, Start, Layout"),
        &[Requirement::MinBuild(22621)], None, default "default", None,
        ["pins" "More pins" [user(ADVANCED, "Start_Layout", 1)],
         "default" "Default" [user_default(ADVANCED, "Start_Layout", 0)],
         "recommendations" "More recent" [user(ADVANCED, "Start_Layout", 2)]];

    "interface.taskbar-labels", Interface,
        "Taskbar buttons",
        "Chooses when windows of one app share a taskbar button.",
        "Never also shows the window title next to the icon.",
        "You reach the right window with one click.",
        "Labels take more room on the taskbar.",
        None Optional Low, Evidence::WindowsSetting("Settings, Personalization, Taskbar, Combine taskbar buttons and hide labels"),
        &[Requirement::MinBuild(22631)], None, default "always", None,
        ["always" "Combine" [user_default(ADVANCED, "TaskbarGlomLevel", 0)],
         "full" "When full" [user(ADVANCED, "TaskbarGlomLevel", 1)],
         "never" "Never" [user(ADVANCED, "TaskbarGlomLevel", 2)]];

    "interface.clock-seconds", Interface,
        "Seconds in the taskbar clock",
        "Shows or hides seconds in the taskbar clock.",
        "Windows itself warns that this uses more power.",
        "You can time things to the second.",
        "The clock redraws every second, which costs a little battery.",
        None Optional Low, Evidence::WindowsSetting("Settings, Personalization, Taskbar, Show seconds in system tray clock"),
        &[Requirement::MinBuild(22621)], None, default "hide", None,
        ["hide" "Hide" [user_default(ADVANCED, "ShowSecondsInSystemClock", 0)],
         "show" "Show" [user(ADVANCED, "ShowSecondsInSystemClock", 1)]];

    "interface.compact-view", Interface,
        "Compact view in File Explorer",
        "Reduces the space between files in File Explorer.",
        "Windows 11 spaces rows for touch screens by default.",
        "More files fit on the screen.",
        "Rows are harder to hit by touch.",
        None Optional Low, Evidence::WindowsSetting("File Explorer, View, Compact view"),
        WINDOWS_11, Explorer, default "off", None,
        ["off" "Off" [user_default(ADVANCED, "UseCompactMode", 0)],
         "on" "On" [user(ADVANCED, "UseCompactMode", 1)]];

    "interface.explorer-history", Interface,
        "Recent files in File Explorer",
        "Shows or hides recent files and frequent folders on the first page of File Explorer.",
        "The files themselves stay where they are.",
        "File Explorer opens without a list of what you worked on.",
        "You must browse to recent files yourself.",
        None Optional Low, Evidence::WindowsSetting("File Explorer, Options, General, Privacy"),
        &[], Explorer, default "show", None,
        ["hide" "Hide" [user(EXPLORER, "ShowRecent", 0), user(EXPLORER, "ShowFrequent", 0)],
         "show" "Show" [user_default(EXPLORER, "ShowRecent", 1), user_default(EXPLORER, "ShowFrequent", 1)]];

    "interface.snap-suggestions", Interface,
        "Snap suggestions",
        "Controls whether Windows offers other windows after you snap one.",
        "Snapping itself keeps working.",
        "The window you snapped keeps the focus.",
        "You must snap the second window yourself.",
        None Optional Low, Evidence::WindowsSetting("Settings, System, Multitasking, Snap windows, When I snap a window, suggest what I can snap next to it"),
        &[], None, default "on", None,
        ["off" "Off" [user(ADVANCED, "SnapAssist", 0)],
         "on" "On" [user_default(ADVANCED, "SnapAssist", 1)]];

    "interface.title-bar-shake", Interface,
        "Title bar window shake",
        "Controls whether shaking a window minimizes all the others.",
        "Windows 11 turns this off by default. Windows 10 had it on.",
        "A quick way to clear the desktop.",
        "Moving a window quickly can minimize everything by accident.",
        None Optional Low, Evidence::WindowsSetting("Settings, System, Multitasking, Title bar window shake"),
        WINDOWS_11, None, default "off", None,
        ["off" "Off" [user_default(ADVANCED, "DisallowShaking", 1)],
         "on" "On" [user(ADVANCED, "DisallowShaking", 0)]];

    "interface.scrollbars", Interface,
        "Scroll bars",
        "Chooses whether scroll bars in Windows apps shrink when you do not use them.",
        "Affects Settings and other modern apps. Games and browsers draw their own.",
        "Full scroll bars are easier to see and grab.",
        "They take slightly more room.",
        None Optional Low, Evidence::WindowsSetting("Settings, Accessibility, Visual effects, Always show scrollbars"),
        &[], None, default "shrink", None,
        ["shrink" "Shrink" [user_default(ACCESSIBILITY, "DynamicScrollbars", 1)],
         "always" "Always show" [user(ACCESSIBILITY, "DynamicScrollbars", 0)]];

    "interface.gallery", Interface,
        "Gallery in File Explorer",
        "Shows or hides Gallery in the side bar of File Explorer.",
        "Windows has no switch for it. This hides the entry for your account and deletes nothing.",
        "A shorter side bar.",
        "Photos no longer have their own page in File Explorer.",
        None Advanced Low, Evidence::Community(WINUTIL),
        &[Requirement::MinBuild(22631)], Explorer, default "show", None,
        ["hide" "Hide" [user(GALLERY, "System.IsPinnedToNameSpaceTree", 0)],
         "show" "Show" [user_default(GALLERY, "System.IsPinnedToNameSpaceTree", 1)]];

    "interface.home", Interface,
        "Home in File Explorer",
        "Shows or hides Home in the side bar of File Explorer.",
        "Windows has no switch for it. Choose This PC under File Explorer opens to as well, or Explorer still starts at Home.",
        "A shorter side bar without recent files.",
        "Pinned and recent files are harder to reach.",
        None Advanced Low, Evidence::Community(WINUTIL),
        &[Requirement::MinBuild(22621)], Explorer, default "show", None,
        ["hide" "Hide" [user(HOME, "System.IsPinnedToNameSpaceTree", 0)],
         "show" "Show" [user_default(HOME, "System.IsPinnedToNameSpaceTree", 1)]];

    "interface.folder-types", Interface,
        "Automatic folder types",
        "Controls whether File Explorer guesses a layout from what a folder contains.",
        "Explorer reads the files in a folder to decide between music, pictures and general layouts. General skips that for folders you have not opened yet.",
        "Large download folders can open sooner.",
        "New picture folders open as a list instead of thumbnails.",
        Background Advanced Low, Evidence::Community(WINUTIL),
        &[], Explorer, default "automatic", None,
        ["general" "General" [target(registry(Hive::CurrentUser, ALL_FOLDERS, "FolderType"), Value::Text(text("NotSpecified")), &[])],
         "automatic" "Automatic" [user_unset(ALL_FOLDERS, "FolderType")]];

    "interface.sign-in-blur", Interface,
        "Blur on the sign-in screen",
        "Shows the sign-in picture sharp or blurred.",
        "Uses a Windows policy for the whole PC.",
        "Your picture stays visible while you sign in.",
        "None beyond personal taste.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-logon"),
        &[], None, default "blurred", None,
        ["sharp" "Sharp" [machine(POLICY_SYSTEM, "DisableAcrylicBackgroundOnLogon", 1)],
         "blurred" "Blurred" [machine_unset(POLICY_SYSTEM, "DisableAcrylicBackgroundOnLogon")]];

    "interface.notification-center", Interface,
        "Notification centre",
        "Removes the notification centre and its calendar from the taskbar.",
        "Pop-up notifications still appear. They are gone once they close.",
        "No panel opens when you reach for the clock.",
        "You cannot look back at missed notifications, and the calendar goes with it.",
        None Advanced Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-taskbar"),
        &[], Explorer, default "shown", None,
        ["removed" "Removed" [machine(POLICY_EXPLORER, "DisableNotificationCenter", 1)],
         "shown" "Shown" [machine_unset(POLICY_EXPLORER, "DisableNotificationCenter")]];
];
