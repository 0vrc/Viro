use super::{ABSENT, machine, machine_default, machine_unset, target, text};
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

const DNS_CLIENT: &str = r"SOFTWARE\Policies\Microsoft\Windows NT\DNSClient";
const IPV6: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters";

const fn adapter_off(property: &'static str) -> Target {
    adapter(property, Value::Text(text("0")), &[])
}

const fn adapter_default(property: &'static str) -> Target {
    adapter(property, Value::SystemDefault, ABSENT)
}

pub static MORE: &[Tweak] = tweaks![
    "network.flow-control", Network,
        "Flow control",
        "Stops the network adapter from obeying pause requests from the router or switch.",
        "Changes the standard *FlowControl property of the network adapter in use.",
        "One busy device can no longer pause your traffic through the same switch.",
        "Large transfers can lose packets and slow down on a busy network.",
        Latency Advanced Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows-hardware/drivers/network/enumeration-keywords"),
        &[], Reboot, default "default", None,
        ["off" "Off" [adapter_off("*FlowControl")],
         "default" "Driver default" [adapter_default("*FlowControl")]];

    "network.segment-coalescing", Network,
        "Receive segment coalescing",
        "Stops the network adapter from joining several TCP packets into one before Windows sees them.",
        "Changes *RscIPv4 and *RscIPv6 on the network adapter in use. Games that use UDP do not change.",
        "TCP packets reach the game without waiting for the next one.",
        "More processor time during fast downloads.",
        Latency Advanced Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows-hardware/drivers/network/standardized-inf-keywords-for-rsc"),
        &[], Reboot, default "default", None,
        ["off" "Off" [adapter_off("*RscIPv4"), adapter_off("*RscIPv6")],
         "default" "Driver default" [adapter_default("*RscIPv4"), adapter_default("*RscIPv6")]];

    "network.packet-coalescing", Network,
        "Wi-Fi packet coalescing",
        "Stops the adapter from holding back broadcast packets to save power.",
        "Changes the standard *PacketCoalescing property. Mostly found on Wi-Fi adapters.",
        "Finding games and devices on your own network can be quicker.",
        "Slightly more power use on battery.",
        Latency Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows-hardware/drivers/network/standardized-inf-keywords-for-packet-coalescing"),
        &[], Reboot, default "default", None,
        ["off" "Off" [adapter_off("*PacketCoalescing")],
         "default" "Driver default" [adapter_default("*PacketCoalescing")]];

    "network.send-offload", Network,
        "Large send offload",
        "Makes Windows cut large transfers into packets instead of the network adapter.",
        "Changes *LsoV2IPv4 and *LsoV2IPv6 on the network adapter in use.",
        "Can fix slow or broken uploads with a faulty adapter driver.",
        "More processor time during uploads. No gain if uploads already work.",
        None Advanced Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows-hardware/drivers/network/using-registry-values-to-enable-and-disable-task-offloading"),
        &[], Reboot, default "default", None,
        ["off" "Off" [adapter_off("*LsoV2IPv4"), adapter_off("*LsoV2IPv6")],
         "default" "Driver default" [adapter_default("*LsoV2IPv4"), adapter_default("*LsoV2IPv6")]];

    "network.wake", Network,
        "Wake on network traffic",
        "Stops network traffic from waking this PC from sleep.",
        "Changes *WakeOnMagicPacket and *WakeOnPattern on the network adapter in use.",
        "The PC stays asleep until you wake it.",
        "You cannot start this PC from another device.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows-hardware/drivers/network/standardized-inf-keywords-for-power-management"),
        &[], Reboot, default "default", None,
        ["off" "Off" [adapter_off("*WakeOnMagicPacket"), adapter_off("*WakeOnPattern")],
         "default" "Driver default" [adapter_default("*WakeOnMagicPacket"), adapter_default("*WakeOnPattern")]];

    "network.address-preference", Network,
        "IPv4 before IPv6",
        "Makes Windows try IPv4 first when a server offers both.",
        "Microsoft recommends this over turning IPv6 off, which breaks parts of Windows.",
        "Can avoid slow connections when your provider's IPv6 is poor.",
        "Servers that are faster over IPv6 are reached the slower way.",
        Latency Advanced Low, Evidence::Documented("https://learn.microsoft.com/en-us/troubleshoot/windows-server/networking/configure-ipv6-in-windows"),
        &[], Reboot, default "windows", None,
        ["ipv-four" "IPv4 first" [machine(IPV6, "DisabledComponents", 0x20)],
         "windows" "Windows default" [machine_default(IPV6, "DisabledComponents", 0)]];

    "network.local-names", Network,
        "Local name lookups",
        "Stops Windows from asking every PC on the network when DNS does not know a name.",
        "The policy is called Turn off multicast name resolution. Attackers on public Wi-Fi answer these questions to steal passwords.",
        "Safer on networks you share with strangers.",
        "Some old devices cannot be reached by name.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-dnsclient"),
        &[], Reboot, default "on", None,
        ["off" "Off" [machine(DNS_CLIENT, "EnableMulticast", 0)],
         "on" "On" [machine_unset(DNS_CLIENT, "EnableMulticast")]];

    "network.dns-everywhere", Network,
        "DNS on every connection",
        "Stops Windows from asking every connection at once for a website address.",
        "The policy is called Turn off smart multi-homed name resolution. Windows normally asks all connections and takes the first answer.",
        "While a VPN is on, names are not also sent to your normal provider.",
        "Lookups can be slower when one connection does not answer.",
        None Optional Low, Evidence::Documented("https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-dnsclient"),
        &[], Reboot, default "on", None,
        ["off" "Off" [machine(DNS_CLIENT, "DisableSmartNameResolution", 1)],
         "on" "On" [machine_unset(DNS_CLIENT, "DisableSmartNameResolution")]];
];
