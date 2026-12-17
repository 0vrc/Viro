use super::{machine, machine_unset, service};
use crate::resource::{StartType, Target};
use crate::tweak::{Category, Choice, Evidence, Impact, Requirement, Restart, Risk, Tier, Tweak};

const UPDATE: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate";
const AUTOMATIC_UPDATE: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU";

pub static TWEAKS: &[Tweak] = &[
    Tweak {
        id: "services.diagnostics",
        category: Category::Services,
        title: "Connected User Experiences and Telemetry",
        effect: "Controls the service that sends diagnostic data to Microsoft.",
        detail: "The service name is DiagTrack. Windows works without it.",
        benefit: "One less background service, and no diagnostic uploads.",
        downside: "Feedback Hub and some Windows Insider features stop working.",
        impact: Impact::Background,
        tier: Tier::Optional,
        risk: Risk::Moderate,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows/privacy/configure-windows-diagnostic-data-in-your-organization",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::Reboot,
        choices: &[
            Choice {
                id: "disabled",
                label: "Disabled",
                targets: &[service("DiagTrack", StartType::Disabled)],
            },
            Choice {
                id: "automatic",
                label: "Automatic",
                targets: &[service("DiagTrack", StartType::Automatic)],
            },
        ],
        windows_default: "automatic",
        recommended: None,
    },
    Tweak {
        id: "services.offline-maps",
        category: Category::Services,
        title: "Downloaded Maps Manager",
        effect: "Controls the service that updates offline maps.",
        detail: "The service name is MapsBroker. With Manual, Windows starts it only when an app asks.",
        benefit: "One less service at startup.",
        downside: "Offline maps update only while an app uses them.",
        impact: Impact::Background,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::WindowsSetting("Services, Downloaded Maps Manager"),
        requires: &[],
        policy: &[],
        restart: Restart::Reboot,
        choices: &[
            Choice {
                id: "manual",
                label: "Manual",
                targets: &[service("MapsBroker", StartType::Manual)],
            },
            Choice {
                id: "automatic",
                label: "Automatic",
                targets: &[service("MapsBroker", StartType::AutomaticDelayed)],
            },
        ],
        windows_default: "automatic",
        recommended: None,
    },
    Tweak {
        id: "services.search-index",
        category: Category::Services,
        title: "Windows Search indexing",
        effect: "Controls the service that indexes your files for search.",
        detail: "The service name is WSearch. Indexing already slows down while you use the PC.",
        benefit: "No background disk work from indexing. Mainly noticeable on hard disks.",
        downside: "Searching files in Start and File Explorer is much slower, and Outlook search can stop working.",
        impact: Impact::Background,
        tier: Tier::Advanced,
        risk: Risk::Moderate,
        evidence: Evidence::WindowsSetting("Services, Windows Search"),
        requires: &[],
        policy: &[],
        restart: Restart::Reboot,
        choices: &[
            Choice {
                id: "disabled",
                label: "Disabled",
                targets: &[service("WSearch", StartType::Disabled)],
            },
            Choice {
                id: "automatic",
                label: "Automatic",
                targets: &[service("WSearch", StartType::AutomaticDelayed)],
            },
        ],
        windows_default: "automatic",
        recommended: None,
    },
    Tweak {
        id: "services.preloading",
        category: Category::Services,
        title: "SysMain app preloading",
        effect: "Controls the service that loads apps you often use into spare memory.",
        detail: "Once called Superfetch. The memory it uses is released as soon as a game needs it.",
        benefit: "Can stop constant disk activity on a PC with a hard disk.",
        downside: "Apps open more slowly, and it can also turn off memory compression.",
        impact: Impact::Background,
        tier: Tier::Advanced,
        risk: Risk::Moderate,
        evidence: Evidence::WindowsSetting("Services, SysMain"),
        requires: &[],
        policy: &[],
        restart: Restart::Reboot,
        choices: &[
            Choice {
                id: "disabled",
                label: "Disabled",
                targets: &[service("SysMain", StartType::Disabled)],
            },
            Choice {
                id: "automatic",
                label: "Automatic",
                targets: &[service("SysMain", StartType::Automatic)],
            },
        ],
        windows_default: "automatic",
        recommended: None,
    },
    Tweak {
        id: "services.print-spooler",
        category: Category::Services,
        title: "Print Spooler",
        effect: "Controls the service behind all printing.",
        detail: "The service name is Spooler. Choose Disabled only if you never print.",
        benefit: "One less background service, and no exposure to printing security flaws.",
        downside: "Nothing can print, and Print to PDF stops working.",
        impact: Impact::Background,
        tier: Tier::Advanced,
        risk: Risk::Moderate,
        evidence: Evidence::WindowsSetting("Services, Print Spooler"),
        requires: &[],
        policy: &[],
        restart: Restart::Reboot,
        choices: &[
            Choice {
                id: "disabled",
                label: "Disabled",
                targets: &[service("Spooler", StartType::Disabled)],
            },
            Choice {
                id: "automatic",
                label: "Automatic",
                targets: &[service("Spooler", StartType::Automatic)],
            },
        ],
        windows_default: "automatic",
        recommended: None,
    },
    Tweak {
        id: "updates.drivers",
        category: Category::Updates,
        title: "Drivers from Windows Update",
        effect: "Controls whether Windows Update may replace your drivers.",
        detail: "Security and feature updates continue as normal.",
        benefit: "Windows cannot replace a graphics driver you chose with an older one.",
        downside: "You must update drivers yourself, including ones that fix security flaws.",
        impact: Impact::None,
        tier: Tier::Optional,
        risk: Risk::Moderate,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-update",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "excluded",
                label: "Excluded",
                targets: &[machine(UPDATE, "ExcludeWUDriversInQualityUpdate", 1)],
            },
            Choice {
                id: "included",
                label: "Included",
                targets: &[machine_unset(UPDATE, "ExcludeWUDriversInQualityUpdate")],
            },
        ],
        windows_default: "included",
        recommended: None,
    },
    Tweak {
        id: "updates.restart",
        category: Category::Updates,
        title: "Automatic restart for updates",
        effect: "Stops a scheduled update from restarting the PC while someone is signed in.",
        detail: "Updates still install. Windows waits for you to restart.",
        benefit: "No restart in the middle of a game or a long task.",
        downside: "Updates are not complete until you restart, so do not leave it for weeks.",
        impact: Impact::None,
        tier: Tier::Optional,
        risk: Risk::Moderate,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows/deployment/update/waas-restart",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "ask",
                label: "Wait for me",
                targets: &[machine(
                    AUTOMATIC_UPDATE,
                    "NoAutoRebootWithLoggedOnUsers",
                    1,
                )],
            },
            Choice {
                id: "windows",
                label: "Windows decides",
                targets: &[machine_unset(
                    AUTOMATIC_UPDATE,
                    "NoAutoRebootWithLoggedOnUsers",
                )],
            },
        ],
        windows_default: "windows",
        recommended: None,
    },
];

const fn disabled(name: &'static str) -> Target {
    service(name, StartType::Disabled)
}

const fn manual(name: &'static str) -> Target {
    service(name, StartType::Manual)
}

const fn automatic(name: &'static str) -> Target {
    service(name, StartType::Automatic)
}

/// Services that do nothing on many PCs. The defaults come from the component
/// manifests that Windows itself installs from.
pub static MORE: &[Tweak] = tweaks![
    "services.xbox", Services,
        "Xbox services",
        "Controls the services behind Xbox sign-in, cloud saves and Xbox networking.",
        "Covers XblAuthManager, XblGameSave and XboxNetApiSvc. Windows starts them only when a game asks. The service for Xbox controllers is left alone.",
        "Nothing Xbox runs if you play only on Steam, Epic or similar.",
        "Game Pass, Minecraft and every game with Xbox sign-in stop working.",
        Background Advanced Moderate, Evidence::WindowsSetting("Services, Xbox Live Auth Manager"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("XblAuthManager"), disabled("XblGameSave"), disabled("XboxNetApiSvc")],
         "manual" "Manual" [manual("XblAuthManager"), manual("XblGameSave"), manual("XboxNetApiSvc")]];

    "services.diagnostic-policy", Services,
        "Diagnostic Policy Service",
        "Controls the service that looks for problems and powers the Windows troubleshooters.",
        "It also records which apps used the network and how much power they drew.",
        "One less service that writes to disk.",
        "Troubleshooters stop working, and the app history in Task Manager stays empty.",
        Background Advanced Moderate, Evidence::WindowsSetting("Services, Diagnostic Policy Service"),
        &[], Reboot, default "automatic", None,
        ["disabled" "Disabled" [disabled("DPS")],
         "manual" "Manual" [manual("DPS")],
         "automatic" "Automatic" [automatic("DPS")]];

    "services.data-usage", Services,
        "Data Usage",
        "Controls the service that counts how much data each app uses.",
        "Windows also uses it for data limits and metered connections.",
        "One less service at startup.",
        "The data usage page in Settings stops counting, and data limits no longer work.",
        Background Advanced Low, Evidence::WindowsSetting("Services, Data Usage"),
        &[], Reboot, default "automatic", None,
        ["disabled" "Disabled" [disabled("DusmSvc")],
         "automatic" "Automatic" [automatic("DusmSvc")]];

    "services.link-tracking", Services,
        "Distributed Link Tracking Client",
        "Controls the service that repairs shortcuts when a file moves to another drive or PC.",
        "Shortcuts to files that stay in place never need it.",
        "One less service at startup.",
        "Shortcuts to files you move to another drive can break.",
        Background Optional Low, Evidence::WindowsSetting("Services, Distributed Link Tracking Client"),
        &[], Reboot, default "automatic", None,
        ["disabled" "Disabled" [disabled("TrkWks")],
         "manual" "Manual" [manual("TrkWks")],
         "automatic" "Automatic" [automatic("TrkWks")]];

    "services.compatibility", Services,
        "Program Compatibility Assistant",
        "Controls the service that watches programs for known compatibility problems.",
        "It offers a fix when an older program fails to install or run.",
        "Programs start without this check.",
        "Windows no longer offers fixes for old games and programs.",
        Background Advanced Low, Evidence::WindowsSetting("Services, Program Compatibility Assistant Service"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("PcaSvc")],
         "manual" "Manual" [manual("PcaSvc")]];

    "services.inventory", Services,
        "Inventory and Compatibility Appraisal",
        "Controls the service that checks whether your programs fit the next Windows version.",
        "Windows 11 only. It scans installed programs and drivers.",
        "One less scan in the background.",
        "Windows can miss a program that will not survive the next big update.",
        Background Optional Low, Evidence::WindowsSetting("Services, Inventory and Compatibility Appraisal service"),
        &[Requirement::MinBuild(22000)], Reboot, default "automatic", None,
        ["disabled" "Disabled" [disabled("InventorySvc")],
         "manual" "Manual" [manual("InventorySvc")],
         "automatic" "Automatic" [service("InventorySvc", StartType::AutomaticDelayed)]];

    "services.ai-fabric", Services,
        "Windows AI Fabric",
        "Controls the service that runs AI models for Windows and its apps.",
        "Only recent versions of Windows 11 have it.",
        "No AI models load in the background.",
        "AI features in Windows, Photos and Paint stop working.",
        Background Optional Low, Evidence::WindowsSetting("Services, WSAIFabricSvc"),
        &[Requirement::MinBuild(26100)], Reboot, default "automatic", None,
        ["disabled" "Disabled" [disabled("WSAIFabricSvc")],
         "manual" "Manual" [manual("WSAIFabricSvc")],
         "automatic" "Automatic" [automatic("WSAIFabricSvc")]];

    "services.file-sharing", Services,
        "Sharing files and printers",
        "Controls the service that lets other PCs open your shared folders and printers.",
        "The service name is LanmanServer, shown as Server. You can still open folders that other PCs share.",
        "Other devices on the network cannot reach files on this PC.",
        "Your shared folders and printers disappear for everyone else.",
        Background Advanced Moderate, Evidence::WindowsSetting("Services, Server"),
        &[], Reboot, default "automatic", None,
        ["disabled" "Disabled" [disabled("LanmanServer")],
         "automatic" "Automatic" [automatic("LanmanServer")]];

    "services.ip-helper", Services,
        "IP Helper",
        "Controls the service that carries IPv6 traffic over IPv4 networks.",
        "Xbox party chat uses it through Teredo, and WSL uses it to forward ports.",
        "One less service at startup.",
        "Xbox party chat and port forwarding can fail.",
        Background Advanced Moderate, Evidence::WindowsSetting("Services, IP Helper"),
        &[], Reboot, default "automatic", None,
        ["disabled" "Disabled" [disabled("iphlpsvc")],
         "automatic" "Automatic" [automatic("iphlpsvc")]];

    "services.device-discovery", Services,
        "Network device discovery",
        "Controls the services that find TVs, speakers and routers on your network.",
        "Covers SSDPSRV and upnphost. Some games use them to open ports on your router.",
        "This PC stops asking the network which devices are there.",
        "Casting stops finding devices. Games that open router ports through Windows can report a strict NAT.",
        Background Advanced Moderate, Evidence::WindowsSetting("Services, SSDP Discovery"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("SSDPSRV"), disabled("upnphost")],
         "manual" "Manual" [manual("SSDPSRV"), manual("upnphost")]];

    "services.remote-desktop", Services,
        "Remote Desktop",
        "Controls the service that lets someone sign in to this PC from another one.",
        "The service name is TermService. Connecting from this PC to others keeps working.",
        "One less way into the PC.",
        "Nobody can sign in to this PC remotely, you included.",
        None Advanced Moderate, Evidence::WindowsSetting("Services, Remote Desktop Services"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("TermService")],
         "manual" "Manual" [manual("TermService")]];

    "services.remote-registry", Services,
        "Remote Registry",
        "Controls the service that lets other PCs change this PC's registry.",
        "Windows ships with it disabled. Turn it off if another program turned it on.",
        "One less way into the PC.",
        "Company tools that manage PCs from a distance can need it.",
        None Optional Low, Evidence::WindowsSetting("Services, Remote Registry"),
        &[], Reboot, default "disabled", None,
        ["disabled" "Disabled" [disabled("RemoteRegistry")],
         "manual" "Manual" [manual("RemoteRegistry")]];

    "services.web-folders", Services,
        "Web folders",
        "Controls the service that opens WebDAV folders on the internet like a drive.",
        "The service name is WebClient. Ordinary web browsing does not use it.",
        "Attackers have used this service to run files from the internet.",
        "Network drives that use a web address stop working.",
        None Optional Low, Evidence::WindowsSetting("Services, WebClient"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("WebClient")],
         "manual" "Manual" [manual("WebClient")]];

    "services.offline-files", Services,
        "Offline Files",
        "Controls the service that keeps copies of files from a company server.",
        "The service name is CscService. It has nothing to do with OneDrive.",
        "One less service that can start.",
        "Files from a company server are not available offline.",
        Background Optional Low, Evidence::WindowsSetting("Services, Offline Files"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("CscService")],
         "manual" "Manual" [manual("CscService")]];

    "services.media-sharing", Services,
        "Windows Media Player sharing",
        "Controls the service that streams your media library to other devices.",
        "The service name is WMPNetworkSvc. Playing music on this PC does not use it.",
        "Your library is not offered on the network.",
        "TVs and consoles cannot play files from this PC through Windows.",
        Background Optional Low, Evidence::WindowsSetting("Services, Windows Media Player Network Sharing Service"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("WMPNetworkSvc")],
         "manual" "Manual" [manual("WMPNetworkSvc")]];

    "services.hotspot", Services,
        "Mobile hotspot",
        "Controls the service that shares this PC's internet with other devices.",
        "The service name is icssvc. It starts only when you turn the hotspot on.",
        "Nobody can turn this PC into a hotspot.",
        "The mobile hotspot switch stops working.",
        Background Optional Low, Evidence::WindowsSetting("Services, Windows Mobile Hotspot Service"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("icssvc")],
         "manual" "Manual" [manual("icssvc")]];

    "services.phone", Services,
        "Phone service",
        "Controls the service that handles calls on this PC.",
        "The service name is PhoneSvc. Phone Link uses it for calls.",
        "One less service that can start.",
        "Calls through Phone Link stop working.",
        Background Optional Low, Evidence::WindowsSetting("Services, Phone Service"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("PhoneSvc")],
         "manual" "Manual" [manual("PhoneSvc")]];

    "services.payments", Services,
        "Payments and NFC",
        "Controls the service for contactless payments and NFC readers.",
        "The service name is SEMgrSvc. Most desktop PCs have no NFC hardware.",
        "One less service that can start.",
        "Tapping a card or phone on this PC does nothing.",
        Background Optional Low, Evidence::WindowsSetting("Services, Payments and NFC/SE Manager"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("SEMgrSvc")],
         "manual" "Manual" [manual("SEMgrSvc")]];

    "services.smart-card", Services,
        "Smart cards",
        "Controls the service that reads smart cards.",
        "The service name is SCardSvr. It also serves national ID cards and some security keys.",
        "One less service that can start.",
        "Signing in with a company badge or an ID card stops working.",
        Background Optional Low, Evidence::WindowsSetting("Services, Smart Card"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("SCardSvr")],
         "manual" "Manual" [manual("SCardSvr")]];

    "services.sensors", Services,
        "Sensors",
        "Controls the services that read light, motion and position sensors.",
        "Covers SensrSvc, SensorService and SensorDataService. Only useful on tablets and some laptops.",
        "Three fewer services that can start.",
        "Automatic brightness and screen rotation stop working.",
        Background Optional Low, Evidence::WindowsSetting("Services, Sensor Service"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("SensrSvc"), disabled("SensorService"), disabled("SensorDataService")],
         "manual" "Manual" [manual("SensrSvc"), manual("SensorService"), manual("SensorDataService")]];

    "services.scanners", Services,
        "Scanners and cameras",
        "Controls the service that gets pictures from scanners and some cameras.",
        "The service name is stisvc. Webcams do not need it.",
        "One less service that can start.",
        "Scanning stops working.",
        Background Optional Low, Evidence::WindowsSetting("Services, Windows Image Acquisition (WIA)"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("stisvc")],
         "manual" "Manual" [manual("stisvc")]];

    "services.bluetooth", Services,
        "Bluetooth",
        "Controls the service that finds and connects Bluetooth devices.",
        "The service name is bthserv. Choose Disabled only if nothing you own uses Bluetooth.",
        "One less radio service if you never use Bluetooth.",
        "Bluetooth controllers, headsets, mice and keyboards stop working.",
        Background Advanced Moderate, Evidence::WindowsSetting("Services, Bluetooth Support Service"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("bthserv")],
         "manual" "Manual" [manual("bthserv")]];

    "services.insider", Services,
        "Windows Insider",
        "Controls the service behind preview versions of Windows.",
        "The service name is wisvc. Only PCs in the Insider Program use it.",
        "This PC cannot join the Insider Program by accident.",
        "Preview versions stop arriving.",
        Background Optional Low, Evidence::WindowsSetting("Services, Windows Insider Service"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("wisvc")],
         "manual" "Manual" [manual("wisvc")]];

    "services.retail-demo", Services,
        "Retail demo",
        "Controls the service for PCs on display in a shop.",
        "The service name is RetailDemo. It never runs at home.",
        "One less service that can start.",
        "None, unless this PC stands in a shop.",
        Background Optional Low, Evidence::WindowsSetting("Services, Retail Demo Service"),
        &[], Reboot, default "manual", None,
        ["disabled" "Disabled" [disabled("RetailDemo")],
         "manual" "Manual" [manual("RetailDemo")]];
];
