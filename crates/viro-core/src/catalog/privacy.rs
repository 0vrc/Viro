use super::{machine, machine_unset, target, text, user, user_default};
use crate::resource::{Resource, Target, Value};
use crate::tweak::{Category, Choice, Evidence, Impact, Requirement, Restart, Risk, Tier, Tweak};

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

/// Privacy entries share low risk and have no effect on performance.
macro_rules! privacy {
    ($($id:literal, $title:literal, $effect:literal, $detail:literal, $benefit:literal,
       $downside:literal, $evidence:expr, $requires:expr, $restart:ident, default $default:literal,
       $tier:ident $recommended:expr,
       [$($choice:literal $label:literal $targets:expr),+ $(,)?];)+) => {
        &[$(Tweak {
            id: $id,
            category: Category::Privacy,
            title: $title,
            effect: $effect,
            detail: $detail,
            benefit: $benefit,
            downside: $downside,
            impact: Impact::None,
            tier: Tier::$tier,
            risk: Risk::Low,
            evidence: $evidence,
            requires: $requires,
            policy: &[],
            restart: Restart::$restart,
            choices: &[$(Choice { id: $choice, label: $label, targets: &$targets }),+],
            windows_default: $default,
            recommended: $recommended,
        }),+]
    };
}

pub static TWEAKS: &[Tweak] = privacy![
    "privacy.advertising-id",
        "Advertising ID",
        "Controls the ID that apps can use to follow you for ads.",
        "Each account has one ID that Store apps can read.",
        "Apps can no longer link your activity through this ID.",
        "Ads still appear. They are less personal.",
        Evidence::Documented(MANAGE_CONNECTIONS),
        &[], None, default "on",
        Recommended Some("off"),
        ["off" "Off" [user(ADVERTISING, "Enabled", 0)],
         "on" "On" [user_default(ADVERTISING, "Enabled", 1)]];

    "privacy.tailored-experiences",
        "Tailored experiences",
        "Controls whether Microsoft uses your diagnostic data for tips and offers.",
        "This does not change how much data Windows sends.",
        "Your diagnostic data is not used to personalise suggestions.",
        "Tips are more general.",
        Evidence::WindowsSetting("Settings, Privacy and security, Tailored experiences"),
        &[], None, default "on",
        Recommended Some("off"),
        ["off" "Off" [user(PRIVACY, "TailoredExperiencesWithDiagnosticDataEnabled", 0)],
         "on" "On" [user_default(PRIVACY, "TailoredExperiencesWithDiagnosticDataEnabled", 1)]];

    "privacy.suggested-content",
        "Suggested content in Settings",
        "Controls suggestions and offers inside the Settings app.",
        "Covers the three content feeds that Settings shows.",
        "Settings shows only settings.",
        "You do not see new features that Microsoft promotes there.",
        Evidence::WindowsSetting("Settings, Privacy and security, Show me suggested content in the Settings app"),
        &[], None, default "on",
        Recommended Some("off"),
        ["off" "Off" [user(CONTENT, "SubscribedContent-338393Enabled", 0),
                      user(CONTENT, "SubscribedContent-353694Enabled", 0),
                      user(CONTENT, "SubscribedContent-353696Enabled", 0)],
         "on" "On" [user_default(CONTENT, "SubscribedContent-338393Enabled", 1),
                    user_default(CONTENT, "SubscribedContent-353694Enabled", 1),
                    user_default(CONTENT, "SubscribedContent-353696Enabled", 1)]];

    "privacy.tips",
        "Tips and suggestions",
        "Controls notifications with tips while you use Windows.",
        "Security and update notifications are not affected.",
        "Fewer interruptions.",
        "You miss tips about new features.",
        Evidence::WindowsSetting("Settings, System, Notifications, Get tips and suggestions when using Windows"),
        &[], None, default "on",
        Recommended Some("off"),
        ["off" "Off" [user(CONTENT, "SubscribedContent-338389Enabled", 0)],
         "on" "On" [user_default(CONTENT, "SubscribedContent-338389Enabled", 1)]];

    "privacy.start-recommendations",
        "Promotions in Start",
        "Controls tips, shortcuts and new app suggestions in the Start menu.",
        "Recent files and apps stay in the Recommended area.",
        "Start no longer promotes apps.",
        "None for most people.",
        Evidence::WindowsSetting("Settings, Personalization, Start, Show recommendations for tips, shortcuts, new apps, and more"),
        &[Requirement::MinBuild(22621)], None, default "on",
        Recommended Some("off"),
        ["off" "Off" [user(ADVANCED, "Start_IrisRecommendations", 0)],
         "on" "On" [user_default(ADVANCED, "Start_IrisRecommendations", 1)]];

    "privacy.app-launch-tracking",
        "App launch tracking",
        "Controls whether Windows counts the apps you open to improve Start and search.",
        "The count stays on this PC.",
        "Windows keeps no list of the apps you use most.",
        "Start and search no longer put your most used apps first.",
        Evidence::Documented(MANAGE_CONNECTIONS),
        &[], None, default "on",
        Optional None,
        ["off" "Off" [user(ADVANCED, "Start_TrackProgs", 0)],
         "on" "On" [user_default(ADVANCED, "Start_TrackProgs", 1)]];

    "privacy.feedback-requests",
        "Feedback requests",
        "Controls whether Windows asks for your feedback.",
        "Sets the feedback frequency to Never.",
        "No feedback pop-ups.",
        "None for most people.",
        Evidence::Documented(MANAGE_CONNECTIONS),
        &[], None, default "automatic",
        Optional None,
        ["never" "Never" [user(FEEDBACK, "NumberOfSIUFInPeriod", 0)],
         "automatic" "Automatic" [target(super::registry(crate::resource::Hive::CurrentUser, FEEDBACK, "NumberOfSIUFInPeriod"), Value::Absent, &[])]];

    "privacy.activity-history",
        "Activity history",
        "Controls whether Windows records the apps and files you open in a timeline.",
        "Uses a Windows policy, so Windows Settings shows it as managed.",
        "Windows stores no activity timeline.",
        "Features that continue work from another device lose that history.",
        Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy"),
        &[], None, default "on",
        Optional None,
        ["off" "Off" [machine(SYSTEM, "PublishUserActivities", 0)],
         "on" "On" [machine_unset(SYSTEM, "PublishUserActivities")]];

    "privacy.diagnostic-data",
        "Diagnostic data",
        "Limits the data Windows sends to Microsoft to the required level.",
        "Required is the lowest level that Home and Pro allow. Other tools claim to turn it off, but those editions ignore that value.",
        "Optional data, such as the sites and apps you use, is not sent.",
        "Microsoft has less to go on when it investigates a problem on your PC.",
        Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system"),
        &[], None, default "windows",
        Optional None,
        ["required" "Required only" [machine(TELEMETRY, "AllowTelemetry", 1)],
         "windows" "Your setting" [machine_unset(TELEMETRY, "AllowTelemetry")]];

    "privacy.improvement-tasks",
        "Customer experience tasks",
        "Turns two scheduled tasks that collect usage data on or off.",
        "They belong to the Customer Experience Improvement Program.",
        "Two fewer background tasks.",
        "None for most people.",
        Evidence::Documented(MANAGE_CONNECTIONS),
        &[], None, default "on",
        Advanced None,
        ["off" "Off" [task(CONSOLIDATOR, false), task(USB_CEIP, false)],
         "on" "On" [task(CONSOLIDATOR, true), task(USB_CEIP, true)]];

    "privacy.recall",
        "Recall snapshots",
        "Stops Windows from saving pictures of your screen for Recall.",
        "Only Copilot+ PCs have Recall. On other PCs this blocks it in advance.",
        "No record of what was on your screen.",
        "Recall cannot search your past activity.",
        Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai"),
        &[Requirement::MinBuild(26100)], Reboot, default "windows",
        Optional None,
        ["blocked" "Blocked" [machine(AI, "DisableAIDataAnalysis", 1)],
         "windows" "Your setting" [machine_unset(AI, "DisableAIDataAnalysis")]];
];
