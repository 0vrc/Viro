use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    /// Windows ignores it.
    Placebo,
    /// No source and no measurement.
    Unproven,
    /// It makes the PC slower, less stable or less safe.
    Harmful,
    /// Windows refuses the change, even from an administrator.
    Blocked,
}

/// A popular tweak VIRO refuses, shown in the app with the reason.
#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Rejected {
    pub title: &'static str,
    pub verdict: Verdict,
    pub reason: &'static str,
}

const fn rejected(title: &'static str, verdict: Verdict, reason: &'static str) -> Rejected {
    Rejected {
        title,
        verdict,
        reason,
    }
}

pub static REJECTED: &[Rejected] = &[
    rejected(
        "SystemResponsiveness set to 0",
        Verdict::Placebo,
        "Microsoft documents that Windows treats any value below 10 as 20, which is the default.",
    ),
    rejected(
        "Timer resolution tools",
        Verdict::Placebo,
        "Since Windows 10 version 2004, one program's timer request no longer speeds up another. Games that need a finer timer ask for it themselves.",
    ),
    rejected(
        "Unlocking 20% reserved bandwidth",
        Verdict::Placebo,
        "The limit applies only to programs that use Windows quality of service. Nothing is held back from ordinary downloads or games.",
    ),
    rejected(
        "Mouse and keyboard data queue size",
        Verdict::Placebo,
        "This sets how many events can wait in line. It does not make any of them arrive sooner.",
    ),
    rejected(
        "NetworkThrottlingIndex",
        Verdict::Unproven,
        "It limits network traffic only while media plays. We found no current documentation and no measurement that shows a gain in games.",
    ),
    rejected(
        "Win32PrioritySeparation",
        Verdict::Unproven,
        "It changes how long programs run before taking turns. The value most tools set, 26 in hexadecimal, spells out what desktop Windows already does. We found no measurement that favours another one.",
    ),
    rejected(
        "Games task priorities in the registry",
        Verdict::Placebo,
        "Microsoft documents that GPU Priority is not used yet, and Windows already ships with the value 8 that other tools set. The task only affects programs that register for it.",
    ),
    rejected(
        "Policies that remove Windows tips and suggested apps",
        Verdict::Placebo,
        "Windows applies DisableWindowsConsumerFeatures and DisableSoftLanding on Enterprise and Education only. VIRO uses the switches that work on Home and Pro.",
    ),
    rejected(
        "ConnectedSearchUseWeb and DisableWebSearch",
        Verdict::Placebo,
        "Windows' own policy file marks these for Windows 8.1 and older.",
    ),
    rejected(
        "Forcing message signaled interrupts",
        Verdict::Harmful,
        "Current graphics and network drivers turn this on themselves. Forcing it on a device that cannot do it can stop Windows from starting.",
    ),
    rejected(
        "A fixed high priority for every game",
        Verdict::Unproven,
        "Windows already favours the program in front. A fixed priority needs a registry key that security software watches because malware uses it.",
    ),
    rejected(
        "Pinning devices to processor cores",
        Verdict::Unproven,
        "The best core differs on every PC and changes with drivers. We found no measurement that holds across PCs.",
    ),
    rejected(
        "Dynamic tick, HPET and platform clock switches",
        Verdict::Harmful,
        "Microsoft documents these boot options for debugging. Forcing the platform clock makes every time check slower.",
    ),
    rejected(
        "Priority tags on game traffic (DSCP)",
        Verdict::Unproven,
        "Internet providers and most home routers ignore the tags, so nothing changes beyond your own PC.",
    ),
    rejected(
        "Stopping Windows from splitting service hosts",
        Verdict::Harmful,
        "It saves some memory, but then one failing service takes others down with it.",
    ),
    rejected(
        "Closing frozen apps at once when you shut down",
        Verdict::Harmful,
        "Programs that are still saving look frozen too, so this loses work.",
    ),
    rejected(
        "Turning off automatic maintenance",
        Verdict::Harmful,
        "It also stops drive optimization, which solid state drives need to stay fast.",
    ),
    rejected(
        "Turning off SmartScreen or the Mark of the Web",
        Verdict::Harmful,
        "Windows would no longer warn you about a downloaded program that is known to be bad.",
    ),
    rejected(
        "Combining equal memory pages",
        Verdict::Harmful,
        "It makes Windows share equal pages of memory between programs, which Microsoft switched off by default in 2016 after researchers used such sharing to attack its Edge browser.",
    ),
    rejected(
        "Turning off the page file",
        Verdict::Harmful,
        "Games and apps crash when memory runs out, even on PCs with a lot of it.",
    ),
    rejected(
        "Turning off TCP auto-tuning",
        Verdict::Harmful,
        "It caps download speed on fast connections.",
    ),
    rejected(
        "Turning off processor idle states",
        Verdict::Harmful,
        "Every core runs hot all the time, which leaves less room for the boost clock that games need.",
    ),
    rejected(
        "Realtime priority for games or csrss",
        Verdict::Harmful,
        "It can starve the mouse, keyboard and sound of processor time.",
    ),
    rejected(
        "Turning off Spectre and Meltdown protection",
        Verdict::Harmful,
        "Other programs, including web pages, could read passwords from memory.",
    ),
    rejected(
        "Turning off Defender, Firewall or Windows Update",
        Verdict::Harmful,
        "The risk is far greater than any gain. VIRO never does this.",
    ),
    rejected(
        "Registry cleaners",
        Verdict::Harmful,
        "Unused entries cost nothing. Removing the wrong one breaks programs.",
    ),
    rejected(
        "Removing Microsoft Edge by force",
        Verdict::Harmful,
        "Many apps use the same engine to draw their windows, VIRO included.",
    ),
    rejected(
        "Scripts that disable dozens of services",
        Verdict::Harmful,
        "Most of those services do not run until something needs them, so little is saved and features break later.",
    ),
    rejected(
        "Turning off dynamic interrupt steering",
        Verdict::Unproven,
        "Windows 11 version 24H2 moves interrupts between cores. Microsoft documents no switch for it, and the tools that turn it off do not even agree on the registry value.",
    ),
    rejected(
        "Turning off Virtualization-based Security and Hyper-V",
        Verdict::Harmful,
        "It removes the protection against drivers and malware that attack Windows itself, and some anti-cheat, WSL and Android apps need it. VIRO shows Memory Integrity and opens its Windows page instead.",
    ),
    rejected(
        "Timing, DPC and latency presets",
        Verdict::Unproven,
        "They bundle timer, interrupt and priority changes that this list covers one by one. None of the bundles has a source or a measurement of its own.",
    ),
    rejected(
        "Presentation latency and flip model registry values",
        Verdict::Unproven,
        "We found no documentation for these values. The switch Windows has is Optimizations for windowed games, which VIRO offers.",
    ),
    rejected(
        "Turning off checksum and UDP offloads",
        Verdict::Unproven,
        "The network adapter does this work so that the processor does not have to. Turning it off moves the work back, and we found no measurement of a gain in games.",
    ),
    rejected(
        "Changing the TCP congestion provider",
        Verdict::Unproven,
        "It shapes long downloads and uploads, not the small packets of a game, and Windows already uses a modern provider.",
    ),
    rejected(
        "Memory management values such as LargeSystemCache and DisablePagingExecutive",
        Verdict::Harmful,
        "LargeSystemCache favours the file cache over programs, which is the opposite of what games need. Windows rarely moves drivers out of memory anyway.",
    ),
    rejected(
        "Forcing the native NVMe driver",
        Verdict::Harmful,
        "It swaps the driver of the drive Windows starts from through feature flags that Microsoft does not support on Windows 11, and newer builds block it.",
    ),
    rejected(
        "Turning off NVIDIA HDCP or holding the card at full clock",
        Verdict::Harmful,
        "Without HDCP, protected video and some streaming apps stop playing. A fixed full clock adds heat and power use, and a card under load already runs at full clock.",
    ),
    rejected(
        "Turning off NVIDIA telemetry",
        Verdict::Unproven,
        "The telemetry service that older guides switch off is no longer part of current drivers, and NVIDIA documents no other switch.",
    ),
    rejected(
        "The Chrome policy for usage statistics",
        Verdict::Placebo,
        "Chrome reads it on Windows only when the PC belongs to an organisation's domain. Turn it off in Chrome's own settings instead.",
    ),
    rejected(
        "USB polling rate overrides",
        Verdict::Harmful,
        "Raising the rate of a mouse that does not offer it needs a modified, unsigned USB driver. Mice that support a higher rate set it in their own software.",
    ),
    rejected(
        "Changing firmware settings from Windows",
        Verdict::Harmful,
        "Each motherboard stores them differently, and a wrong value can leave the PC unable to start. Change them in the firmware setup, where the maker supports it.",
    ),
    rejected(
        "Suspending programs while a game runs",
        Verdict::Harmful,
        "A suspended program misses messages and can drop its network connections or lose data. Game Mode already holds back background work.",
    ),
    rejected(
        "Turning off Sleep Study",
        Verdict::Unproven,
        "It records how the PC sleeps and uses its battery. We found no measurement of a cost while the PC is awake.",
    ),
    rejected(
        "Turning off disk quotas",
        Verdict::Placebo,
        "Quotas are off on every drive unless an administrator turned them on.",
    ),
    rejected(
        "Bypassing the Windows 11 hardware check",
        Verdict::Harmful,
        "Microsoft does not support Windows 11 on those PCs, and they are not promised updates.",
    ),
    rejected(
        "Changing the region to unlock European privacy choices",
        Verdict::Unproven,
        "Windows decides this from the region chosen during setup, so a later change does not reliably unlock anything, and it changes the Store and apps for your account.",
    ),
    rejected(
        "Turning off Widgets with its policy",
        Verdict::Blocked,
        "Windows 11 refused this policy on a test PC, even from an administrator, and then refused to remove its empty key. Turn Widgets off in Settings, Personalization, Taskbar.",
    ),
];
