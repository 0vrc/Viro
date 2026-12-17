use serde::Serialize;

/// A named set of choices. Applying one opens the normal review, so nothing in
/// it is hidden and any line can be left out.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Profile {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    /// What the profile costs.
    pub cost: &'static str,
    pub choices: &'static [(&'static str, &'static str)],
}

pub static PROFILES: &[Profile] = &[
    Profile {
        id: "balanced",
        title: "Balanced",
        summary: "Every change VIRO recommends, and nothing else. Safe on laptops.",
        cost: "Game Bar can no longer record. Everything else keeps working.",
        choices: &[
            ("gaming.game-mode", "on"),
            ("gaming.game-recording", "off"),
            ("gaming.windowed-games", "on"),
            ("input.accessibility-shortcuts", "off"),
            ("network.delivery-optimization", "off"),
            ("privacy.advertising-id", "off"),
            ("privacy.tailored-experiences", "off"),
            ("privacy.suggested-content", "off"),
            ("privacy.tips", "off"),
            ("privacy.start-recommendations", "off"),
        ],
    },
    Profile {
        id: "gaming",
        title: "Gaming",
        summary: "Smoother play with no real loss on the desktop.",
        cost: "More power and fan noise while plugged in.",
        choices: &[
            ("gaming.game-mode", "on"),
            ("gaming.game-recording", "off"),
            ("gaming.windowed-games", "on"),
            ("gaming.gpu-scheduling", "on"),
            ("gaming.variable-refresh", "on"),
            ("gaming.controller-button", "off"),
            ("input.accessibility-shortcuts", "off"),
            ("network.delivery-optimization", "off"),
            ("power.mode", "performance"),
            ("power.pci-express", "off"),
            ("updates.restart", "ask"),
        ],
    },
    Profile {
        id: "competitive",
        title: "Competitive Gaming",
        summary: "Gaming, plus steadier input and network latency.",
        cost: "More power and heat while plugged in. The desktop pointer feels different.",
        choices: &[
            ("gaming.game-mode", "on"),
            ("gaming.game-recording", "off"),
            ("gaming.windowed-games", "on"),
            ("gaming.gpu-scheduling", "on"),
            ("gaming.controller-button", "off"),
            ("input.accessibility-shortcuts", "off"),
            ("input.pointer-acceleration", "off"),
            ("network.delivery-optimization", "off"),
            ("network.energy-efficient-ethernet", "off"),
            ("power.mode", "performance"),
            ("power.pci-express", "off"),
            ("power.usb-suspend", "off"),
            ("power.energy-preference", "speed"),
            ("updates.restart", "ask"),
        ],
    },
    Profile {
        id: "maximum",
        title: "Maximum Performance",
        summary: "Competitive Gaming, plus power settings made for desktop PCs.",
        cost: "Clearly more power, heat and fan noise, even when idle. A hot laptop can end up slower.",
        choices: &[
            ("gaming.game-mode", "on"),
            ("gaming.game-recording", "off"),
            ("gaming.windowed-games", "on"),
            ("gaming.gpu-scheduling", "on"),
            ("gaming.controller-button", "off"),
            ("input.accessibility-shortcuts", "off"),
            ("input.pointer-acceleration", "off"),
            ("interface.animations", "off"),
            ("interface.transparency", "off"),
            ("network.delivery-optimization", "off"),
            ("network.energy-efficient-ethernet", "off"),
            ("power.plan", "high"),
            ("power.core-parking", "off"),
            ("power.energy-preference", "speed"),
            ("power.minimum-state", "full"),
            ("power.mode", "performance"),
            ("power.pci-express", "off"),
            ("power.usb-suspend", "off"),
            ("services.diagnostics", "disabled"),
            ("services.offline-maps", "manual"),
            ("updates.restart", "ask"),
        ],
    },
];
