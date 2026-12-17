use super::{ABSENT, machine, machine_unset, target, text};
use crate::resource::{Resource, Target, Value};
use crate::tweak::{Category, Choice, Evidence, Impact, Restart, Risk, Tier, Tweak};

const DELIVERY: &str = r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization";

const fn adapter(property: &'static str, value: Value, also: &'static [Value]) -> Target {
    target(
        Resource::Adapter {
            key: None,
            property: text(property),
        },
        value,
        also,
    )
}

const fn connection(name: &'static str, value: Value, also: &'static [Value]) -> Target {
    target(
        Resource::Connection {
            id: None,
            name: text(name),
        },
        value,
        also,
    )
}

const fn dns(servers: &'static str) -> Target {
    target(Resource::Dns { id: None }, Value::Text(text(servers)), &[])
}

pub static TWEAKS: &[Tweak] = &[
    Tweak {
        id: "network.delivery-optimization",
        category: Category::Network,
        title: "Sharing updates with other PCs",
        effect: "Controls whether Windows uploads updates to other PCs over your connection.",
        detail: "Off makes Delivery Optimization download straight from Microsoft, with no sharing between PCs.",
        benefit: "Windows can no longer use your upload bandwidth while you play.",
        downside: "Several PCs in one home each download updates from the internet.",
        impact: Impact::Latency,
        tier: Tier::Recommended,
        risk: Risk::Low,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-deliveryoptimization",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[machine(DELIVERY, "DODownloadMode", 0)],
            },
            Choice {
                id: "windows",
                label: "Windows decides",
                targets: &[machine_unset(DELIVERY, "DODownloadMode")],
            },
        ],
        windows_default: "windows",
        recommended: Some("off"),
    },
    Tweak {
        id: "network.dns",
        category: Category::Network,
        title: "DNS provider",
        effect: "Chooses who turns website names into addresses for the connection in use.",
        detail: "Sets the IPv4 DNS servers of the active connection. IPv6 keeps using the servers from your router.",
        benefit: "Can make sites and game stores start loading sooner. It does not change ping inside a game.",
        downside: "The provider sees the names you look up. Some work, school and hotel networks need their own DNS.",
        impact: Impact::None,
        tier: Tier::Optional,
        risk: Risk::Moderate,
        evidence: Evidence::WindowsSetting(
            "Settings, Network and internet, adapter properties, DNS server assignment",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "automatic",
                label: "Automatic",
                targets: &[dns("")],
            },
            Choice {
                id: "cloudflare",
                label: "Cloudflare",
                targets: &[dns("1.1.1.1,1.0.0.1")],
            },
            Choice {
                id: "google",
                label: "Google",
                targets: &[dns("8.8.8.8,8.8.4.4")],
            },
            Choice {
                id: "quad-nine",
                label: "Quad9",
                targets: &[dns("9.9.9.9,149.112.112.112")],
            },
        ],
        windows_default: "automatic",
        recommended: None,
    },
    Tweak {
        id: "network.energy-efficient-ethernet",
        category: Category::Network,
        title: "Energy-Efficient Ethernet",
        effect: "Stops the wired network adapter from sleeping between packets.",
        detail: "Changes the standard *EEE property of the network adapter in use.",
        benefit: "Can fix short dropouts and latency spikes with some routers and switches.",
        downside: "Slightly more power. No gain if your connection is already stable.",
        impact: Impact::Latency,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows-hardware/drivers/network/standardized-inf-keywords-for-power-management",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::Reboot,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[adapter("*EEE", Value::Text(text("0")), &[])],
            },
            Choice {
                id: "default",
                label: "Driver default",
                targets: &[adapter("*EEE", Value::SystemDefault, ABSENT)],
            },
        ],
        windows_default: "default",
        recommended: None,
    },
    Tweak {
        id: "network.interrupt-moderation",
        category: Category::Network,
        title: "Interrupt moderation",
        effect: "Makes the network adapter report each packet at once instead of in groups.",
        detail: "Changes the standard *InterruptModeration property of the network adapter in use.",
        benefit: "Can save a fraction of a millisecond per packet.",
        downside: "More processor time during downloads, which can lower FPS on slower processors.",
        impact: Impact::Latency,
        tier: Tier::Advanced,
        risk: Risk::Moderate,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/windows-hardware/drivers/network/interrupt-moderation",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::Reboot,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[adapter("*InterruptModeration", Value::Text(text("0")), &[])],
            },
            Choice {
                id: "default",
                label: "Driver default",
                targets: &[adapter(
                    "*InterruptModeration",
                    Value::SystemDefault,
                    ABSENT,
                )],
            },
        ],
        windows_default: "default",
        recommended: None,
    },
    Tweak {
        id: "network.tcp-acknowledgement",
        category: Category::Network,
        title: "Immediate TCP acknowledgement",
        effect: "Confirms every TCP packet at once instead of waiting for a second one.",
        detail: "Sets TcpAckFrequency to 1 on the connection in use. Other tools bundle this under the name Nagle's algorithm.",
        benefit: "Only helps games that use TCP, such as some MMOs. Most shooters use UDP and do not change.",
        downside: "More small packets, which can slow down large transfers.",
        impact: Impact::Latency,
        tier: Tier::Experimental,
        risk: Risk::Moderate,
        evidence: Evidence::Documented(
            "https://learn.microsoft.com/en-us/troubleshoot/windows-server/networking/registry-entry-control-tcp-acknowledgment-behavior",
        ),
        requires: &[],
        policy: &[],
        restart: Restart::Reboot,
        choices: &[
            Choice {
                id: "windows",
                label: "Windows default",
                targets: &[connection("TcpAckFrequency", Value::Number(2), ABSENT)],
            },
            Choice {
                id: "immediate",
                label: "Immediate",
                targets: &[connection("TcpAckFrequency", Value::Number(1), &[])],
            },
        ],
        windows_default: "windows",
        recommended: None,
    },
];
