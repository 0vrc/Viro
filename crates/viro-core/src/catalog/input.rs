use super::{target, text};
use crate::resource::{Parameter, Resource, Target, Value};
use crate::tweak::{Category, Choice, Evidence, Impact, Restart, Risk, Tier, Tweak};

const PARAMETERS: &str =
    "https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow";

const fn flag(parameter: Parameter, on: bool) -> Target {
    target(Resource::Parameter(parameter), Value::Flag(on), &[])
}

const LEVEL_ZERO: &[Value] = &[Value::Text(text("6 10 0"))];

/// Two thresholds and the acceleration level, as Windows stores them. Level 0
/// turns acceleration off whatever the thresholds are.
const fn pointer(values: &'static str, also: &'static [Value]) -> Target {
    target(
        Resource::Parameter(Parameter::PointerAcceleration),
        Value::Text(text(values)),
        also,
    )
}

const fn number(parameter: Parameter, value: u32) -> Target {
    target(Resource::Parameter(parameter), Value::Number(value), &[])
}

pub static TWEAKS: &[Tweak] = &[
    Tweak {
        id: "input.pointer-acceleration",
        category: Category::Input,
        title: "Enhance pointer precision",
        effect: "Controls whether moving the mouse faster also moves the pointer further.",
        detail: "This is mouse acceleration. Games that read the mouse directly ignore it.",
        benefit: "With it off, the same hand movement always gives the same pointer movement.",
        downside: "The pointer feels different on the desktop until you get used to it, most of all on a touchpad.",
        impact: Impact::Latency,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::Documented(PARAMETERS),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[pointer("0 0 0", LEVEL_ZERO)],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[pointer("6 10 1", &[])],
            },
        ],
        windows_default: "on",
        recommended: None,
    },
    Tweak {
        id: "input.accessibility-shortcuts",
        category: Category::Input,
        title: "Sticky, Filter and Toggle Keys shortcuts",
        effect: "Stops repeated Shift or Num Lock presses from opening a pop-up.",
        detail: "Only the keyboard shortcuts change. The features stay available in Settings, Accessibility, Keyboard.",
        benefit: "Holding or tapping Shift in a game no longer drops you to the desktop.",
        downside: "People who use these features must turn them on in Settings.",
        impact: Impact::None,
        tier: Tier::Recommended,
        risk: Risk::Low,
        evidence: Evidence::Documented(PARAMETERS),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[
                    flag(Parameter::StickyKeysShortcut, false),
                    flag(Parameter::FilterKeysShortcut, false),
                    flag(Parameter::ToggleKeysShortcut, false),
                ],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[
                    flag(Parameter::StickyKeysShortcut, true),
                    flag(Parameter::FilterKeysShortcut, true),
                    flag(Parameter::ToggleKeysShortcut, true),
                ],
            },
        ],
        windows_default: "on",
        recommended: Some("off"),
    },
    Tweak {
        id: "input.keyboard-delay",
        category: Category::Input,
        title: "Keyboard repeat delay",
        effect: "Sets how long a key must be held before it starts repeating.",
        detail: "Steps of about a quarter of a second. This affects typing and menus, not how quickly a key press registers.",
        benefit: "Held keys repeat sooner in text and menus.",
        downside: "Letters can repeat by accident if you press keys slowly.",
        impact: Impact::None,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::Documented(PARAMETERS),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "shortest",
                label: "Shortest",
                targets: &[number(Parameter::KeyboardDelay, 0)],
            },
            Choice {
                id: "short",
                label: "Short",
                targets: &[number(Parameter::KeyboardDelay, 1)],
            },
            Choice {
                id: "long",
                label: "Long",
                targets: &[number(Parameter::KeyboardDelay, 2)],
            },
            Choice {
                id: "longest",
                label: "Longest",
                targets: &[number(Parameter::KeyboardDelay, 3)],
            },
        ],
        windows_default: "short",
        recommended: None,
    },
    Tweak {
        id: "interface.animations",
        category: Category::Interface,
        title: "Animation effects",
        effect: "Controls the fades and slides when windows, menus and lists open.",
        detail: "Windows and many apps check this switch before they animate, VIRO included.",
        benefit: "Windows feels quicker because nothing waits for an animation.",
        downside: "Windows looks more abrupt.",
        impact: Impact::None,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::Documented(PARAMETERS),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "off",
                label: "Off",
                targets: &[flag(Parameter::Animations, false)],
            },
            Choice {
                id: "on",
                label: "On",
                targets: &[flag(Parameter::Animations, true)],
            },
        ],
        windows_default: "on",
        recommended: None,
    },
    Tweak {
        id: "interface.menu-delay",
        category: Category::Interface,
        title: "Menu delay",
        effect: "Sets how long Windows waits before opening a submenu.",
        detail: "Windows waits 400 milliseconds by default. Only classic menus use this.",
        benefit: "Submenus in classic menus open sooner.",
        downside: "Submenus can open by accident as the pointer passes over them.",
        impact: Impact::None,
        tier: Tier::Optional,
        risk: Risk::Low,
        evidence: Evidence::Documented(PARAMETERS),
        requires: &[],
        policy: &[],
        restart: Restart::None,
        choices: &[
            Choice {
                id: "short",
                label: "100 ms",
                targets: &[number(Parameter::MenuDelay, 100)],
            },
            Choice {
                id: "medium",
                label: "200 ms",
                targets: &[number(Parameter::MenuDelay, 200)],
            },
            Choice {
                id: "default",
                label: "400 ms",
                targets: &[number(Parameter::MenuDelay, 400)],
            },
        ],
        windows_default: "default",
        recommended: None,
    },
];
