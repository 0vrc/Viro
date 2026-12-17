use super::{WINUTIL, machine, machine_unset, target, text, user, user_default, user_unset};
use crate::resource::{Resource, Target, Value};
use crate::tweak::{Evidence, Requirement, Tweak};

const ADVERTISING: &str = r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo";
const PRIVACY: &str = r"Software\Microsoft\Windows\CurrentVersion\Privacy";
const CONTENT: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const FEEDBACK: &str = r"Software\Microsoft\Siuf\Rules";
const SYSTEM: &str = r"SOFTWARE\Policies\Microsoft\Windows\System";
const TELEMETRY: &str = r"SOFTWARE\Policies\Microsoft\Windows\DataCollection";
const AI: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI";

const MANAGE_CONNECTIONS: &str = "https://learn.microsoft.com/en-us/windows/privacy/manage-connections-from-windows-operating-system-components-to-microsoft-services";

const fn task(path: &'static str, enabled: bool) -> Target {
    target(
        Resource::ScheduledTask { path: text(path) },
        Value::Flag(enabled),
        &[],
    )
}

const CONSOLIDATOR: &str =
    r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator";
const USB_CEIP: &str = r"\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip";

const SEARCH: &str = r"Software\Microsoft\Windows\CurrentVersion\Search";
const SEARCH_SETTINGS: &str = r"Software\Microsoft\Windows\CurrentVersion\SearchSettings";
const ENGAGEMENT: &str = r"Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement";
const LANGUAGES: &str = r"Control Panel\International\User Profile";
const TEXT_INPUT: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\TextInput";
const MACHINE_EXPLORER: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer";
const PAINT: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint";
const SPEECH: &str = r"SOFTWARE\Policies\Microsoft\InputPersonalization";
const LOCATION: &str = r"SOFTWARE\Policies\Microsoft\Windows\LocationAndSensors";
const SETTING_SYNC: &str = r"SOFTWARE\Policies\Microsoft\Windows\SettingSync";
const APP_PRIVACY: &str = r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy";
const APP_COMPAT: &str = r"SOFTWARE\Policies\Microsoft\Windows\AppCompat";
const ERROR_REPORTING: &str = r"SOFTWARE\Policies\Microsoft\Windows\Windows Error Reporting";
const EDGE: &str = r"SOFTWARE\Policies\Microsoft\Edge";
const FIREFOX: &str = r"SOFTWARE\Policies\Mozilla\Firefox";
const VISUAL_STUDIO: &str = r"SOFTWARE\Policies\Microsoft\VisualStudio\SQM";
const POLICY_EXPLORER: &str = r"SOFTWARE\Policies\Microsoft\Windows\Explorer";

pub static TWEAKS: &[Tweak] = tweaks![
    "privacy.advertising-id", Privacy,
        "Advertising ID",
        "Controls the ID that apps can use to follow you for ads.",
        "Each account has one ID that Store apps can read.",
        "Apps can no longer link your activity through this ID.",
        "Ads still appear. They are less personal.",
        None Recommended Low, Evidence::WindowsSetting("Settings, Privacy and security, General, Let apps show me personalized ads by using my advertising ID"),
        &[], None, default "on", Some("off"),
        ["off" "Off" [user(ADVERTISING, "Enabled", 0)],
         "on" "On" [user_default(ADVERTISING, "Enabled", 1)]];

    "privacy.tailored-experiences", Privacy,
        "Tailored experiences",
        "Controls whether Microsoft uses your diagnostic data for tips and offers.",
        "This does not change how much data Windows sends.",
        "Your diagnostic data is not used to personalise suggestions.",
        "Tips are more general.",
        None Recommended Low, Evidence::WindowsSetting("Settings, Privacy and security, Tailored experiences"),
        &[], None, default "on", Some("off"),
        ["off" "Off" [user(PRIVACY, "TailoredExperiencesWithDiagnosticDataEnabled", 0)],
         "on" "On" [user_default(PRIVACY, "TailoredExperiencesWithDiagnosticDataEnabled", 1)]];

    "privacy.suggested-content", Privacy,
        "Suggested content in Settings",
        "Controls suggestions and offers inside the Settings app.",
        "Covers the three content feeds that Settings shows.",
        "Settings shows only settings.",
        "You do not see new features that Microsoft promotes there.",
        None Recommended Low, Evidence::WindowsSetting("Settings, Privacy and security, Show me suggested content in the Settings app"),
        &[], None, default "on", Some("off"),
        ["off" "Off" [user(CONTENT, "SubscribedContent-338393Enabled", 0),
                      user(CONTENT, "SubscribedContent-353694Enabled", 0),
                      user(CONTENT, "SubscribedContent-353696Enabled", 0)],
         "on" "On" [user_default(CONTENT, "SubscribedContent-338393Enabled", 1),
                    user_default(CONTENT, "SubscribedContent-353694Enabled", 1),
                    user_default(CONTENT, "SubscribedContent-353696Enabled", 1)]];

    "privacy.tips", Privacy,
        "Tips and suggestions",
        "Controls notifications with tips while you use Windows.",
        "Security and update notifications are not affected.",
        "Fewer interruptions.",
        "You miss tips about new features.",
        None Recommended Low, Evidence::WindowsSetting("Settings, System, Notifications, Get tips and suggestions when using Windows"),
        &[], None, default "on", Some("off"),
        ["off" "Off" [user(CONTENT, "SubscribedContent-338389Enabled", 0)],
         "on" "On" [user_default(CONTENT, "SubscribedContent-338389Enabled", 1)]];

    "privacy.start-recommendations", Privacy,
        "Promotions in Start",
        "Controls tips, shortcuts and new app suggestions in the Start menu.",
        "Recent files and apps stay in the Recommended area.",
        "Start no longer promotes apps.",
        "None for most people.",
        None Recommended Low, Evidence::WindowsSetting("Settings, Personalization, Start, Show recommendations for tips, shortcuts, new apps, and more"),
        &[Requirement::MinBuild(22621)], None, default "on", Some("off"),
        ["off" "Off" [user(ADVANCED, "Start_IrisRecommendations", 0)],
         "on" "On" [user_default(ADVANCED, "Start_IrisRecommendations", 1)]];

    "privacy.app-launch-tracking", Privacy,
        "App launch tracking",
        "Controls whether Windows counts the apps you open to improve Start and search.",
        "The count stays on this PC.",
        "Windows keeps no list of the apps you use most.",
        "Start and search no longer put your most used apps first.",
        None Optional Low, Evidence::WindowsSetting("Settings, Privacy and security, General, Let Windows improve Start and search results by tracking app launches"),
        &[], None, default "on", None,
        ["off" "Off" [user(ADVANCED, "Start_TrackProgs", 0)],
         "on" "On" [user_default(ADVANCED, "Start_TrackProgs", 1)]];

    "privacy.feedback-requests", Privacy,
        "Feedback requests",
        "Controls whether Windows asks for your feedback.",
        "Sets the feedback frequency to Never.",
        "No feedback pop-ups.",
        "None for most people.",
        None Optional Low, Evidence::WindowsSetting("Settings, Privacy and security, Diagnostics and feedback, Feedback frequency"),
        &[], None, default "automatic", None,
        ["never" "Never" [user(FEEDBACK, "NumberOfSIUFInPeriod", 0)],
         "automatic" "Automatic" [target(super::registry(crate::resource::Hive::CurrentUser, FEEDBACK, "NumberOfSIUFInPeriod"), Value::Absent, &[])]];

    "privacy.activity-history", Privacy,
        "Activity history",
        "Controls whether Windows records the apps and files you open in a timeline.",
        "Uses a Windows policy, so Windows Settings shows it as managed.",
        "Windows stores no activity timeline.",
        "Features that continue work from another device lose that history.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy"),
        &[], None, default "on", None,
        ["off" "Off" [machine(SYSTEM, "PublishUserActivities", 0)],
         "on" "On" [machine_unset(SYSTEM, "PublishUserActivities")]];

    "privacy.diagnostic-data", Privacy,
        "Diagnostic data",
        "Limits the data Windows sends to Microsoft to the required level.",
        "Required is the lowest level that Home and Pro allow. Other tools claim to turn it off, but those editions ignore that value.",
        "Optional data, such as the sites and apps you use, is not sent.",
        "Microsoft has less to go on when it investigates a problem on your PC.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system"),
        &[], None, default "windows", None,
        ["required" "Required only" [machine(TELEMETRY, "AllowTelemetry", 1)],
         "windows" "Your setting" [machine_unset(TELEMETRY, "AllowTelemetry")]];

    "privacy.improvement-tasks", Privacy,
        "Customer experience tasks",
        "Turns two scheduled tasks that collect usage data on or off.",
        "They belong to the Customer Experience Improvement Program.",
        "Two fewer background tasks.",
        "None for most people.",
        None Advanced Low, Evidence::Documented(MANAGE_CONNECTIONS),
        &[], None, default "on", None,
        ["off" "Off" [task(CONSOLIDATOR, false), task(USB_CEIP, false)],
         "on" "On" [task(CONSOLIDATOR, true), task(USB_CEIP, true)]];

    "privacy.recall", Privacy,
        "Recall snapshots",
        "Stops Windows from saving pictures of your screen for Recall.",
        "Only Copilot+ PCs have Recall. On other PCs this blocks it in advance.",
        "No record of what was on your screen.",
        "Recall cannot search your past activity.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai"),
        &[Requirement::MinBuild(26100)], Reboot, default "windows", None,
        ["blocked" "Blocked" [machine(AI, "DisableAIDataAnalysis", 1)],
         "windows" "Your setting" [machine_unset(AI, "DisableAIDataAnalysis")]];

    "privacy.explorer-offers", Privacy,
        "Offers in File Explorer",
        "Controls messages from OneDrive and other sync providers inside File Explorer.",
        "Windows calls these sync provider notifications. Most of them promote OneDrive or Microsoft 365.",
        "File Explorer shows only your files.",
        "You also miss real notices from a sync provider.",
        None Recommended Low, Evidence::WindowsSetting("File Explorer, Options, View, Show sync provider notifications"),
        &[], None, default "on", Some("off"),
        ["off" "Off" [user(ADVANCED, "ShowSyncProviderNotifications", 0)],
         "on" "On" [user_default(ADVANCED, "ShowSyncProviderNotifications", 1)]];

    "privacy.setup-suggestions", Privacy,
        "Reminders to finish setup",
        "Controls the full-screen page that asks you to finish setting up this PC.",
        "It offers Microsoft 365, OneDrive and Edge after some updates.",
        "Windows goes straight to the desktop after an update.",
        "None for most people.",
        None Recommended Low, Evidence::WindowsSetting("Settings, System, Notifications, Suggest ways to get the most out of Windows"),
        &[], None, default "on", Some("off"),
        ["off" "Off" [user(ENGAGEMENT, "ScoobeSystemSettingEnabled", 0)],
         "on" "On" [user_default(ENGAGEMENT, "ScoobeSystemSettingEnabled", 1)]];

    "privacy.welcome-pages", Privacy,
        "Welcome pages after updates",
        "Controls the pages that show what is new after an update.",
        "Updates install the same way.",
        "No extra page after an update.",
        "You do not see what changed.",
        None Recommended Low, Evidence::WindowsSetting("Settings, System, Notifications, Show the Windows welcome experience"),
        &[], None, default "on", Some("off"),
        ["off" "Off" [user(CONTENT, "SubscribedContent-310093Enabled", 0)],
         "on" "On" [user_default(CONTENT, "SubscribedContent-310093Enabled", 1)]];

    "privacy.lock-screen-tips", Privacy,
        "Tips on the lock screen",
        "Controls fun facts and tips over your lock screen picture.",
        "Applies when the lock screen shows a picture or a slideshow. Windows spotlight keeps its own text.",
        "Your picture has no text on it.",
        "None for most people.",
        None Recommended Low, Evidence::WindowsSetting("Settings, Personalization, Lock screen, Get fun facts, tips, tricks, and more"),
        &[], None, default "on", Some("off"),
        ["off" "Off" [user(CONTENT, "RotatingLockScreenOverlayEnabled", 0), user(CONTENT, "SubscribedContent-338387Enabled", 0)],
         "on" "On" [user_default(CONTENT, "RotatingLockScreenOverlayEnabled", 1), user_default(CONTENT, "SubscribedContent-338387Enabled", 1)]];

    "privacy.start-account-notices", Privacy,
        "Account notices in Start",
        "Controls notices about your Microsoft account in the Start menu.",
        "These ask you to back up files or finish your account.",
        "No badge on your account picture.",
        "You can miss a real problem with your account.",
        None Optional Low, Evidence::WindowsSetting("Settings, Personalization, Start, Show account-related notifications"),
        &[Requirement::MinBuild(22631)], None, default "on", None,
        ["off" "Off" [user(ADVANCED, "Start_AccountNotifications", 0)],
         "on" "On" [user_default(ADVANCED, "Start_AccountNotifications", 1)]];

    "privacy.recent-items", Privacy,
        "Recently opened items",
        "Controls whether Start, jump lists and File Explorer list the files you opened.",
        "Turning it off can also clear the list. Undo turns the list back on, but cannot bring its old contents back.",
        "Nobody sees your recent files by opening a menu.",
        "Right-clicking an app on the taskbar no longer offers its recent files.",
        None Optional Low, Evidence::WindowsSetting("Settings, Personalization, Start, Show recommended files in Start, recent files in File Explorer, and items in Jump Lists"),
        &[], None, default "on", None,
        ["off" "Off" [user(ADVANCED, "Start_TrackDocs", 0)],
         "on" "On" [user_default(ADVANCED, "Start_TrackDocs", 1)]];

    "privacy.search-highlights", Privacy,
        "Search highlights",
        "Controls the daily pictures and articles in the search box and search page.",
        "Windows downloads new ones each day.",
        "Search opens without news or adverts.",
        "None for most people.",
        None Recommended Low, Evidence::WindowsSetting("Settings, Privacy and security, Search permissions, Show search highlights"),
        &[], None, default "on", Some("off"),
        ["off" "Off" [user(SEARCH_SETTINGS, "IsDynamicSearchBoxEnabled", 0)],
         "on" "On" [user_default(SEARCH_SETTINGS, "IsDynamicSearchBoxEnabled", 1)]];

    "privacy.cloud-search", Privacy,
        "Cloud results in Windows Search",
        "Controls whether Windows Search includes your OneDrive, Outlook and work files online.",
        "Covers both personal and work or school accounts.",
        "What you type in search is not sent to look through your accounts.",
        "You only find files that are on this PC.",
        None Optional Low, Evidence::WindowsSetting("Settings, Privacy and security, Search permissions, Cloud content search"),
        &[], None, default "on", None,
        ["off" "Off" [user(SEARCH_SETTINGS, "IsMSACloudSearchEnabled", 0), user(SEARCH_SETTINGS, "IsAADCloudSearchEnabled", 0)],
         "on" "On" [user_default(SEARCH_SETTINGS, "IsMSACloudSearchEnabled", 1), user_default(SEARCH_SETTINGS, "IsAADCloudSearchEnabled", 1)]];

    "privacy.search-history", Privacy,
        "Search history on this PC",
        "Controls whether Windows remembers what you searched for.",
        "The history stays on this PC.",
        "No list of earlier searches.",
        "Windows no longer suggests your earlier searches.",
        None Optional Low, Evidence::WindowsSetting("Settings, Privacy and security, Search permissions, Search history on this device"),
        &[], None, default "on", None,
        ["off" "Off" [user(SEARCH_SETTINGS, "IsDeviceSearchHistoryEnabled", 0)],
         "on" "On" [user_default(SEARCH_SETTINGS, "IsDeviceSearchHistoryEnabled", 1)]];

    "privacy.start-web-search", Privacy,
        "Web results in Start",
        "Controls whether Start sends what you type to Bing and shows web results.",
        "Microsoft does not document this value, so a Windows update can make it stop working. The policy other tools use instead is marked for Windows 8.1 only.",
        "Start finds only your apps, files and settings.",
        "No web answers in Start.",
        Background Advanced Low, Evidence::Community(WINUTIL),
        &[], SignOut, default "on", None,
        ["off" "Off" [user(SEARCH, "BingSearchEnabled", 0)],
         "on" "On" [user_default(SEARCH, "BingSearchEnabled", 1)]];

    "privacy.language-list", Privacy,
        "Language list for websites",
        "Controls whether websites can read the languages you set in Windows.",
        "Sites use it to choose a language for you.",
        "One less detail that sites can use to recognise you.",
        "Some sites open in English instead of your language.",
        None Optional Low, Evidence::WindowsSetting("Settings, Privacy and security, General, Let websites show me locally relevant content by accessing my language list"),
        &[], None, default "allowed", None,
        ["blocked" "Blocked" [user(LANGUAGES, "HttpAcceptLanguageOptOut", 1)],
         "allowed" "Allowed" [user_unset(LANGUAGES, "HttpAcceptLanguageOptOut")]];

    "privacy.typing-data", Privacy,
        "Inking and typing data",
        "Stops Windows from sending what you write and type to improve recognition.",
        "Your personal dictionary on this PC keeps working.",
        "Samples of your writing are not sent to Microsoft.",
        "None that you will notice.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-textinput"),
        &[], None, default "windows", None,
        ["blocked" "Blocked" [machine(TEXT_INPUT, "AllowLinguisticDataCollection", 0)],
         "windows" "Your setting" [machine_unset(TEXT_INPUT, "AllowLinguisticDataCollection")]];

    "privacy.online-speech", Privacy,
        "Online speech recognition",
        "Stops apps from sending your voice to Microsoft to turn it into text.",
        "Speech recognition that runs on this PC keeps working.",
        "Your voice stays on this PC.",
        "Voice typing with the Windows key and H can stop working.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy"),
        &[], None, default "windows", None,
        ["blocked" "Blocked" [machine(SPEECH, "AllowInputPersonalization", 0)],
         "windows" "Your setting" [machine_unset(SPEECH, "AllowInputPersonalization")]];

    "privacy.location", Privacy,
        "Location",
        "Turns off location for Windows and every app on this PC.",
        "Uses a Windows policy, so the switch in Settings is locked.",
        "No app can ask where you are.",
        "Find my device, automatic time zone and local weather stop working.",
        None Optional Moderate, Evidence::Documented(MANAGE_CONNECTIONS),
        &[], None, default "windows", None,
        ["blocked" "Blocked" [machine(LOCATION, "DisableLocation", 1)],
         "windows" "Your setting" [machine_unset(LOCATION, "DisableLocation")]];

    "privacy.settings-sync", Privacy,
        "Settings sync",
        "Stops Windows from copying your settings between PCs through your account.",
        "Covers the theme, passwords, language and other Windows settings.",
        "Changes on one PC, including the ones VIRO makes, do not reach another.",
        "A new PC does not pick up your settings.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-settingsync"),
        &[], None, default "windows", None,
        ["blocked" "Blocked" [machine(SETTING_SYNC, "DisableSettingSync", 2), machine(SETTING_SYNC, "DisableSettingSyncUserOverride", 1)],
         "windows" "Your setting" [machine_unset(SETTING_SYNC, "DisableSettingSync"), machine_unset(SETTING_SYNC, "DisableSettingSyncUserOverride")]];

    "privacy.clipboard-sync", Privacy,
        "Clipboard across devices",
        "Stops Windows from sending what you copy to your other devices.",
        "Clipboard history on this PC keeps working.",
        "Passwords and text you copy stay on this PC.",
        "You cannot copy on one PC and paste on another.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy"),
        &[], None, default "windows", None,
        ["blocked" "Blocked" [machine(SYSTEM, "AllowCrossDeviceClipboard", 0)],
         "windows" "Your setting" [machine_unset(SYSTEM, "AllowCrossDeviceClipboard")]];

    "privacy.cross-device", Privacy,
        "Cross-device experiences",
        "Stops other devices on your account from finding this PC and continuing your work on it.",
        "The policy is called Continue experiences on this device.",
        "This PC does not announce itself to your other devices.",
        "Nearby sharing and Phone Link features can stop working.",
        None Advanced Moderate, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-grouppolicy"),
        &[], Reboot, default "windows", None,
        ["blocked" "Blocked" [machine(SYSTEM, "EnableCdp", 0)],
         "windows" "Your setting" [machine_unset(SYSTEM, "EnableCdp")]];

    "privacy.app-diagnostics", Privacy,
        "Diagnostic access for apps",
        "Stops Store apps from reading details about other running apps.",
        "Ordinary desktop programs are not affected.",
        "An app cannot see which other apps you run.",
        "Monitoring apps from the Store show less.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy"),
        &[], None, default "windows", None,
        ["blocked" "Blocked" [machine(APP_PRIVACY, "LetAppsGetDiagnosticInfo", 2)],
         "windows" "Your setting" [machine_unset(APP_PRIVACY, "LetAppsGetDiagnosticInfo")]];

    "privacy.error-reports", Privacy,
        "Windows Error Reporting",
        "Stops Windows from sending crash reports to Microsoft.",
        "Programs still close when they crash, without a report.",
        "Crash reports can hold parts of open documents. They stay on this PC.",
        "Microsoft and app makers do not learn about the crash, and you get no suggested fix.",
        Background Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-errorreporting"),
        &[], None, default "on", None,
        ["off" "Off" [machine(ERROR_REPORTING, "Disabled", 1)],
         "on" "On" [machine_unset(ERROR_REPORTING, "Disabled")]];

    "privacy.app-inventory", Privacy,
        "Program inventory",
        "Stops Windows from listing your programs, files and drivers for Microsoft.",
        "Covers the Inventory Collector and Application Telemetry. Microsoft uses the list to check whether programs work with the next Windows version.",
        "One less scan in the background.",
        "Windows can miss a program that will not survive the next big update.",
        Background Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-appcompat"),
        &[], Reboot, default "on", None,
        ["off" "Off" [machine(APP_COMPAT, "DisableInventory", 1), machine(APP_COMPAT, "AITEnable", 0)],
         "on" "On" [machine_unset(APP_COMPAT, "DisableInventory"), machine_unset(APP_COMPAT, "AITEnable")]];

    "privacy.online-tips", Privacy,
        "Online tips in Settings",
        "Stops the Settings app from downloading tips and help for each page.",
        "The settings themselves are the same.",
        "Settings does not contact Microsoft for tips.",
        "No help links beside settings.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-settings"),
        &[], None, default "on", None,
        ["off" "Off" [machine(MACHINE_EXPLORER, "AllowOnlineTips", 0)],
         "on" "On" [machine_unset(MACHINE_EXPLORER, "AllowOnlineTips")]];

    "privacy.cloud-files", Privacy,
        "Account files in File Explorer",
        "Stops File Explorer from listing recent files from your account in the cloud.",
        "The policy is called Show files based on your account and cloud provider activity.",
        "Home opens without contacting your account.",
        "Files that others shared with you no longer appear in Home.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-fileexplorer"),
        &[Requirement::MinBuild(22621)], Explorer, default "on", None,
        ["off" "Off" [machine(POLICY_EXPLORER, "DisableGraphRecentItems", 1)],
         "on" "On" [machine_unset(POLICY_EXPLORER, "DisableGraphRecentItems")]];

    "privacy.lock-screen-notifications", Privacy,
        "Notifications on the lock screen",
        "Stops apps from showing notifications while the PC is locked.",
        "They still wait for you after you sign in.",
        "Nobody can read your messages on a locked PC.",
        "You must sign in to see them.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowslogon"),
        &[], None, default "shown", None,
        ["hidden" "Hidden" [machine(SYSTEM, "DisableLockScreenAppNotifications", 1)],
         "shown" "Shown" [machine_unset(SYSTEM, "DisableLockScreenAppNotifications")]];

    "privacy.click-to-do", Privacy,
        "Click to Do",
        "Turns off the AI actions that read what is on your screen.",
        "Only Copilot+ PCs have Click to Do. On other PCs this blocks it in advance.",
        "Windows does not analyse your screen when you hold the Windows key and click.",
        "No AI actions for text and pictures on screen.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai"),
        &[Requirement::MinBuild(26100)], SignOut, default "windows", None,
        ["blocked" "Blocked" [machine(AI, "DisableClickToDo", 1)],
         "windows" "Your setting" [machine_unset(AI, "DisableClickToDo")]];

    "privacy.settings-agent", Privacy,
        "AI search in Settings",
        "Turns off the AI model that answers searches in the Settings app.",
        "Ordinary search in Settings keeps working.",
        "The model does not load when you open Settings.",
        "You must search for a setting by its name.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai"),
        &[Requirement::MinBuild(26100)], None, default "windows", None,
        ["blocked" "Blocked" [machine(AI, "DisableSettingsAgent", 1)],
         "windows" "Your setting" [machine_unset(AI, "DisableSettingsAgent")]];

    "privacy.paint-ai", Privacy,
        "AI tools in Paint",
        "Removes Image Creator, Cocreator and generative fill from Paint.",
        "Uses the three policies Windows has for Paint.",
        "Pictures you open in Paint are not sent to a service.",
        "Paint can no longer generate pictures.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai"),
        &[Requirement::MinBuild(22621)], None, default "windows", None,
        ["removed" "Removed" [machine(PAINT, "DisableImageCreator", 1), machine(PAINT, "DisableCocreator", 1), machine(PAINT, "DisableGenerativeFill", 1)],
         "windows" "Windows default" [machine_unset(PAINT, "DisableImageCreator"), machine_unset(PAINT, "DisableCocreator"), machine_unset(PAINT, "DisableGenerativeFill")]];

    "privacy.edge-diagnostics", Privacy,
        "Edge diagnostic data",
        "Stops Microsoft Edge from sending data about how you use the browser.",
        "Uses the DiagnosticData policy. Edge then says that your organisation manages it, and applies it after Edge restarts.",
        "Edge sends no usage or crash data of its own.",
        "Microsoft cannot use your crashes to fix Edge.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/diagnosticdata"),
        &[], None, default "windows", None,
        ["off" "Off" [machine(EDGE, "DiagnosticData", 0)],
         "required" "Required data only" [machine(EDGE, "DiagnosticData", 1)],
         "windows" "Your setting" [machine_unset(EDGE, "DiagnosticData")]];

    "privacy.firefox-telemetry", Privacy,
        "Firefox telemetry",
        "Stops Firefox from sending usage data and studies to Mozilla.",
        "Uses the DisableTelemetry policy. Only matters if you use Firefox, which then says that your organisation manages it.",
        "Firefox sends no usage data and runs no studies.",
        "Mozilla cannot use your data to fix Firefox, and you cannot join studies.",
        None Optional Low, Evidence::Documented("https://mozilla.github.io/policy-templates/#disabletelemetry"),
        &[], None, default "windows", None,
        ["off" "Off" [machine(FIREFOX, "DisableTelemetry", 1)],
         "windows" "Your setting" [machine_unset(FIREFOX, "DisableTelemetry")]];

    "privacy.visual-studio", Privacy,
        "Visual Studio Customer Experience Improvement Program",
        "Stops Visual Studio from sending optional usage data to Microsoft.",
        "Uses the policy that Microsoft documents for the program. Only matters if Visual Studio or its build tools are installed.",
        "Visual Studio sends no optional usage data.",
        "You can no longer change the choice inside Visual Studio while the policy is set.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/visualstudio/ide/diagnostic-data-collection"),
        &[], None, default "windows", None,
        ["off" "Off" [machine(VISUAL_STUDIO, "OptIn", 0)],
         "windows" "Your setting" [machine_unset(VISUAL_STUDIO, "OptIn")]];
];
