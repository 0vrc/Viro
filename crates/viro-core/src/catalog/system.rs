use super::{
    ABSENT, WINUTIL, machine, machine_default, machine_unset, registry, target, user, user_default,
    user_unset,
};
use crate::resource::{Hive, Target, Value};
use crate::tweak::{Evidence, Requirement, Tweak};

const FILE_SYSTEM: &str = r"SYSTEM\CurrentControlSet\Control\FileSystem";
const CRASH: &str = r"SYSTEM\CurrentControlSet\Control\CrashControl";
const SESSION: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager";
const ASSISTANCE: &str = r"SYSTEM\CurrentControlSet\Control\Remote Assistance";
const SERIALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize";
const APP_PRIVACY: &str = r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy";
const DEVICE_METADATA: &str = r"SOFTWARE\Policies\Microsoft\Windows\Device Metadata";
const ONEDRIVE: &str = r"SOFTWARE\Policies\Microsoft\Windows\OneDrive";
const STORE: &str = r"SOFTWARE\Policies\Microsoft\WindowsStore";
const UPDATE: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate";
const MACHINE_SYSTEM: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
const MACHINE_EXPLORER: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer";
const EDGE: &str = r"SOFTWARE\Policies\Microsoft\Edge";
const CHROME: &str = r"SOFTWARE\Policies\Google\Chrome";

/// Windows sets the top bit itself when it manages the value.
const LAST_ACCESS_WINDOWS: &[Value] = &[
    Value::Number(0x8000_0003),
    Value::Number(2),
    Value::Number(3),
    Value::Absent,
];

const fn last_access(value: u32, also: &'static [Value]) -> Target {
    target(
        registry(
            Hive::LocalMachine,
            FILE_SYSTEM,
            "NtfsDisableLastAccessUpdate",
        ),
        Value::Number(value),
        also,
    )
}

pub static TWEAKS: &[Tweak] = tweaks![
    "system.background-apps", System,
        "Background apps",
        "Stops every Store app from running while you are not using it.",
        "Uses a Windows policy. Ordinary desktop programs such as Discord and Steam are not affected.",
        "Fewer apps wake up while you play.",
        "Mail, calendar, alarms and messages from Store apps arrive only while the app is open.",
        Background Optional Moderate, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy"),
        &[], None, default "windows", None,
        ["blocked" "Blocked" [machine(APP_PRIVACY, "LetAppsRunInBackground", 2)],
         "windows" "Your setting" [machine_unset(APP_PRIVACY, "LetAppsRunInBackground")]];

    "system.edge-background", System,
        "Microsoft Edge in the background",
        "Stops Edge from starting with Windows and from running after you close it.",
        "Covers startup boost and background apps. Edge then says that your organisation manages it, because it sees a policy.",
        "Frees the memory Edge holds while it is closed.",
        "Edge takes longer to open the first time.",
        Background Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/startupboostenabled"),
        &[], None, default "windows", None,
        ["off" "Off" [machine(EDGE, "StartupBoostEnabled", 0), machine(EDGE, "BackgroundModeEnabled", 0)],
         "windows" "Your setting" [machine_unset(EDGE, "StartupBoostEnabled"), machine_unset(EDGE, "BackgroundModeEnabled")]];

    "system.edge-extras", System,
        "Extras in Microsoft Edge",
        "Removes the side bar, shopping offers, rewards and recommendations from Edge.",
        "Uses four Edge policies. Edge then says that your organisation manages it.",
        "Edge shows only web pages.",
        "No coupons or price history while you shop.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/hubssidebarenabled"),
        &[], None, default "windows", None,
        ["removed" "Removed" [machine(EDGE, "HubsSidebarEnabled", 0), machine(EDGE, "EdgeShoppingAssistantEnabled", 0), machine(EDGE, "ShowMicrosoftRewards", 0), machine(EDGE, "ShowRecommendationsEnabled", 0)],
         "windows" "Your setting" [machine_unset(EDGE, "HubsSidebarEnabled"), machine_unset(EDGE, "EdgeShoppingAssistantEnabled"), machine_unset(EDGE, "ShowMicrosoftRewards"), machine_unset(EDGE, "ShowRecommendationsEnabled")]];

    "system.edge-personalization", System,
        "Edge browsing data for ads",
        "Stops Edge from sending your browsing history to Microsoft for ads and news.",
        "The policy is PersonalizationReportingEnabled. Edge then says that your organisation manages it.",
        "The sites you visit are not used to choose ads.",
        "Ads and news in Edge are less personal.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/personalizationreportingenabled"),
        &[], None, default "windows", None,
        ["blocked" "Blocked" [machine(EDGE, "PersonalizationReportingEnabled", 0)],
         "windows" "Your setting" [machine_unset(EDGE, "PersonalizationReportingEnabled")]];

    "system.chrome-background", System,
        "Google Chrome in the background",
        "Stops Chrome from running after you close its last window.",
        "Only matters if you use Chrome. Chrome then says that your organisation manages it, because it sees a policy.",
        "Chrome frees its memory when you close it.",
        "Extensions and web apps cannot notify you while Chrome is closed.",
        Background Optional Low, Evidence::Documented("https://chromeenterprise.google/policies/background-mode-enabled/"),
        &[], None, default "windows", None,
        ["off" "Off" [machine(CHROME, "BackgroundModeEnabled", 0)],
         "windows" "Your setting" [machine_unset(CHROME, "BackgroundModeEnabled")]];

    "system.onedrive", System,
        "OneDrive file sync",
        "Stops OneDrive from syncing files on this PC.",
        "Files that exist only online stay in your account. You can reach them at onedrive.com.",
        "OneDrive no longer runs or uploads in the background.",
        "Desktop and Documents stop being backed up. Files that show a cloud icon cannot be opened from this PC.",
        Background Advanced Moderate, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system"),
        &[], Reboot, default "allowed", None,
        ["blocked" "Blocked" [machine(ONEDRIVE, "DisableFileSyncNGSC", 1)],
         "allowed" "Allowed" [machine_unset(ONEDRIVE, "DisableFileSyncNGSC")]];

    "system.device-apps", System,
        "Apps from device makers",
        "Stops Windows from downloading the app that belongs to a device you plug in.",
        "Covers apps that arrive through device metadata. Drivers still install.",
        "A new mouse or headset does not bring its own software with it.",
        "You must download a maker's app yourself if you want it.",
        Background Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-deviceinstallation"),
        &[], None, default "windows", None,
        ["blocked" "Blocked" [machine(DEVICE_METADATA, "PreventDeviceMetadataFromNetwork", 1)],
         "windows" "Your setting" [machine_unset(DEVICE_METADATA, "PreventDeviceMetadataFromNetwork")]];

    "system.firmware-apps", System,
        "Programs from the motherboard",
        "Stops Windows from running a program that the PC's firmware hands over at startup.",
        "The feature is called the Windows Platform Binary Table. Microsoft documents the table, but not this switch.",
        "Maker utilities stop coming back after you remove them.",
        "Anti-theft software in some laptops relies on it.",
        Background Advanced Moderate, Evidence::Community(WINUTIL),
        &[], Reboot, default "allowed", None,
        ["blocked" "Blocked" [machine(SESSION, "DisableWpbtExecution", 1)],
         "allowed" "Allowed" [machine_default(SESSION, "DisableWpbtExecution", 0)]];

    "system.store-updates", System,
        "Automatic app updates",
        "Stops the Microsoft Store from updating apps by itself.",
        "You can still update apps by hand in the Store. Windows updates are separate and continue.",
        "No app downloads while you play.",
        "Apps miss security fixes until you update them.",
        Background Advanced Moderate, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-applicationmanagement"),
        &[], None, default "windows", None,
        ["off" "Off" [machine(STORE, "AutoDownload", 2)],
         "windows" "Your setting" [machine_unset(STORE, "AutoDownload")]];

    "system.startup-delay", System,
        "Delay before startup apps",
        "Removes the pause Windows takes before it opens your startup apps.",
        "Windows waits so that the desktop is ready first. Microsoft does not document this value.",
        "Startup apps can open a few seconds sooner.",
        "The desktop can feel slower right after you sign in.",
        None Experimental Low, Evidence::Community("https://github.com/valleyofdoom/PC-Tuning"),
        &[], SignOut, default "windows", None,
        ["none" "No delay" [user(SERIALIZE, "StartupDelayInMSec", 0)],
         "windows" "Windows default" [user_unset(SERIALIZE, "StartupDelayInMSec")]];

    "system.long-paths", System,
        "Long file paths",
        "Lets programs use file paths longer than 260 characters.",
        "Only programs that say they support long paths change. Game mods and developer tools often need this.",
        "No more errors about a path that is too long.",
        "Older programs may not open files that newer ones created.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/win32/fileio/maximum-file-path-limitation"),
        &[], Reboot, default "off", None,
        ["off" "Off" [machine_default(FILE_SYSTEM, "LongPathsEnabled", 0)],
         "on" "On" [machine(FILE_SYSTEM, "LongPathsEnabled", 1)]];

    "system.last-access", System,
        "Last access time",
        "Controls whether Windows notes when each file was last read.",
        "Windows already turns this off by itself on large drives.",
        "Slightly fewer writes when many files are read.",
        "Backup and cleanup tools that look for unused files get it wrong.",
        Background Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/fsutil-behavior"),
        &[], Reboot, default "windows", None,
        ["off" "Off" [last_access(0x8000_0001, &[Value::Number(1)])],
         "windows" "Windows decides" [last_access(0x8000_0002, LAST_ACCESS_WINDOWS)]];

    "system.short-names", System,
        "Short file names",
        "Controls the old eight-letter name that Windows stores beside each file name.",
        "Existing short names stay. Only new files are affected.",
        "Folders with very many files open slightly faster.",
        "Some very old installers fail without short names.",
        Background Advanced Moderate, Evidence::Documented("https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/fsutil-behavior"),
        &[], Reboot, default "windows", None,
        ["off" "Off" [machine(FILE_SYSTEM, "NtfsDisable8dot3NameCreation", 1)],
         "windows" "Set per drive" [target(registry(Hive::LocalMachine, FILE_SYSTEM, "NtfsDisable8dot3NameCreation"), Value::Number(2), ABSENT)]];

    "system.crash-restart", System,
        "Restart after a blue screen",
        "Controls whether Windows restarts by itself after a blue screen.",
        "Windows saves the error details either way.",
        "You have time to read the error code.",
        "The PC stays off line until you press the power button.",
        None Optional Low, Evidence::WindowsSetting("System Properties, Advanced, Startup and Recovery, Automatically restart"),
        &[], Reboot, default "restart", None,
        ["wait" "Wait" [machine(CRASH, "AutoReboot", 0)],
         "restart" "Restart" [machine_default(CRASH, "AutoReboot", 1)]];

    "system.remote-assistance", System,
        "Remote Assistance",
        "Controls whether you can invite someone to control this PC through Remote Assistance.",
        "This is the older Windows feature. Quick Assist is a separate app and keeps working.",
        "One less way into the PC.",
        "Nobody can help you through Remote Assistance.",
        None Optional Low, Evidence::WindowsSetting("System Properties, Remote, Allow Remote Assistance connections to this computer"),
        &[], None, default "on", None,
        ["off" "Off" [machine(ASSISTANCE, "fAllowToGetHelp", 0)],
         "on" "On" [machine_default(ASSISTANCE, "fAllowToGetHelp", 1)]];

    "system.autoplay", System,
        "AutoPlay for drives",
        "Stops Windows from acting by itself when you plug in a drive.",
        "Turns off AutoPlay and AutoRun for every kind of drive.",
        "A bad USB stick cannot start anything by being plugged in.",
        "You must open a drive yourself.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-autoplay"),
        &[], None, default "windows", None,
        ["off" "Off" [machine(MACHINE_EXPLORER, "NoDriveTypeAutoRun", 255), machine(MACHINE_EXPLORER, "NoAutorun", 1)],
         "windows" "Your setting" [machine_unset(MACHINE_EXPLORER, "NoDriveTypeAutoRun"), machine_unset(MACHINE_EXPLORER, "NoAutorun")]];

    "system.status-messages", System,
        "Detailed startup messages",
        "Shows what Windows is doing while it starts, signs you in and shuts down.",
        "Replaces Please wait with the name of each step.",
        "You can see which step is slow.",
        "None beyond more text on screen.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-logon"),
        &[], None, default "off", None,
        ["off" "Off" [machine_unset(MACHINE_SYSTEM, "VerboseStatus")],
         "on" "On" [machine(MACHINE_SYSTEM, "VerboseStatus", 1)]];

    "system.sign-in-after-restart", System,
        "Automatic sign-in after an update",
        "Stops Windows from signing you in by itself after an update restarts the PC.",
        "Windows normally signs you in and locks the screen, so that your apps can open first.",
        "Nothing opens for your account until you sign in.",
        "Signing in after an update takes longer.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowslogon"),
        &[], None, default "windows", None,
        ["off" "Off" [machine(MACHINE_SYSTEM, "DisableAutomaticRestartSignOn", 1)],
         "windows" "Your setting" [machine_unset(MACHINE_SYSTEM, "DisableAutomaticRestartSignOn")]];

    "updates.feature-delay", Updates,
        "Delay big Windows updates",
        "Waits before installing a new yearly version of Windows.",
        "Monthly security updates are not delayed. Windows Home ignores this policy.",
        "Others find the problems in a new version first.",
        "New features arrive later.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/deployment/update/waas-configure-wufb"),
        &[Requirement::NotHome], None, default "none", None,
        ["none" "No delay" [machine_unset(UPDATE, "DeferFeatureUpdates"), machine_unset(UPDATE, "DeferFeatureUpdatesPeriodInDays")],
         "two-months" "60 days" [machine(UPDATE, "DeferFeatureUpdates", 1), machine(UPDATE, "DeferFeatureUpdatesPeriodInDays", 60)],
         "six-months" "180 days" [machine(UPDATE, "DeferFeatureUpdates", 1), machine(UPDATE, "DeferFeatureUpdatesPeriodInDays", 180)]];

    "system.error-details", System,
        "Details on the blue screen",
        "Shows the technical values of an error on the blue screen.",
        "Windows saves the same values in the crash file either way.",
        "You can look up an error without special tools.",
        "None beyond more text on the blue screen.",
        None Advanced Low, Evidence::Community(WINUTIL),
        &[], Reboot, default "hide", None,
        ["hide" "Hide" [machine_default(CRASH, "DisplayParameters", 0)],
         "show" "Show" [machine(CRASH, "DisplayParameters", 1)]];

    "system.call-volume", System,
        "Game volume during calls",
        "Chooses what Windows does to other sounds when a call starts.",
        "Windows lowers every other sound by 80% when it notices a call, which includes voice chat in some games.",
        "Game sound stays at the level you set.",
        "Calls can be harder to hear.",
        None Optional Low, Evidence::WindowsSetting("Control Panel, Sound, Communications"),
        &[], None, default "lower", None,
        ["mute" "Mute" [user(DUCKING, "UserDuckingPreference", 0)],
         "lower" "Lower 80%" [user_default(DUCKING, "UserDuckingPreference", 1)],
         "half" "Lower 50%" [user(DUCKING, "UserDuckingPreference", 2)],
         "nothing" "Do nothing" [user(DUCKING, "UserDuckingPreference", 3)]];
];

const DUCKING: &str = r"Software\Microsoft\Multimedia\Audio";
