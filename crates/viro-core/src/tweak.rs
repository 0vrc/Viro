//! What a tweak is. Tweaks are data, and the engine does the work.

use serde::{Deserialize, Serialize};

use crate::facts::Facts;
use crate::resource::{Resource, Scope, Target};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Category {
    Gaming,
    Power,
    Input,
    Network,
    Interface,
    Privacy,
    Services,
    System,
    Updates,
}

/// Where in Windows a person would look for the setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Place {
    /// Windows has its own switch, or it belongs to a device or a power plan.
    Windows,
    /// Only the registry holds it.
    Registry,
    /// Windows or a browser reads it as a policy.
    Policy,
    Services,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Tier {
    Recommended,
    Optional,
    Advanced,
    Experimental,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Risk {
    Low,
    Moderate,
    High,
}

/// The kind of benefit to expect. `None` means no effect on performance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Impact {
    Fps,
    Latency,
    Background,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Restart {
    None,
    Explorer,
    SignOut,
    Reboot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(tag = "kind", content = "source", rename_all = "camelCase")]
pub enum Evidence {
    /// Microsoft or the hardware maker documents the setting at this address.
    Documented(&'static str),
    /// The same switch exists in Windows at this place.
    WindowsSetting(&'static str),
    /// Known from public use only. Never enough for a Recommended tweak.
    Community(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Requirement {
    MinBuild(u32),
    MaxBuild(u32),
    /// A PC without a battery.
    Desktop,
    GpuScheduling,
    PowerPlan(u128),
    /// Excludes AMD processors that steer games by parking cores.
    NoParkingDependentCpu,
    /// Windows Home ignores some update policies.
    NotHome,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Choice {
    pub id: &'static str,
    pub label: &'static str,
    #[serde(skip)]
    pub targets: &'static [Target],
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Tweak {
    pub id: &'static str,
    pub category: Category,
    pub title: &'static str,
    /// What changes, in one sentence.
    pub effect: &'static str,
    /// How it works, for people who want to know.
    pub detail: &'static str,
    pub benefit: &'static str,
    pub downside: &'static str,
    pub impact: Impact,
    pub tier: Tier,
    pub risk: Risk,
    pub evidence: Evidence,
    #[serde(skip)]
    pub requires: &'static [Requirement],
    /// When any of these is set, an organisation controls this setting.
    #[serde(skip)]
    pub policy: &'static [Resource],
    pub restart: Restart,
    pub choices: &'static [Choice],
    /// The choice Windows ships with.
    pub windows_default: &'static str,
    /// The choice VIRO suggests. Only Recommended tweaks have one.
    pub recommended: Option<&'static str>,
}

impl Tweak {
    pub fn choice(&self, id: &str) -> Option<&'static Choice> {
        self.choices.iter().find(|choice| choice.id == id)
    }

    /// Every setting of a tweak is written by the same process.
    pub fn scope(&self) -> Scope {
        self.choices[0].targets[0].resource.scope()
    }

    /// Follows from what the tweak writes, so an entry cannot be filed wrongly.
    pub fn place(&self) -> Place {
        let mut registry_only = true;
        for target in self.choices[0].targets {
            match &target.resource {
                Resource::Service { .. } => return Place::Services,
                Resource::Registry { key, .. } if key.contains(r"\Policies\") => {
                    return Place::Policy;
                }
                Resource::Registry { .. }
                | Resource::RegistryField { .. }
                | Resource::Connection { .. } => {}
                _ => registry_only = false,
            }
        }
        match self.evidence {
            Evidence::Documented(_) | Evidence::Community(_) if registry_only => Place::Registry,
            _ => Place::Windows,
        }
    }

    /// The technical name people know the setting by, such as a service name.
    pub fn technical_name(&self) -> String {
        match &self.choices[0].targets[0].resource {
            Resource::Service { name }
            | Resource::Registry { name, .. }
            | Resource::Connection { name, .. } => name.to_string(),
            Resource::RegistryField { field, .. } => field.to_string(),
            Resource::Adapter { property, .. } => property.to_string(),
            _ => String::new(),
        }
    }

    /// Why this PC cannot use the tweak, if it cannot.
    pub fn unmet(&self, facts: &Facts) -> Option<String> {
        self.requires
            .iter()
            .find_map(|requirement| requirement.unmet(facts))
    }
}

impl Requirement {
    fn unmet(&self, facts: &Facts) -> Option<String> {
        let (met, reason) = match self {
            Self::MinBuild(build) => (
                facts.build >= *build,
                format!("Needs Windows build {build} or later"),
            ),
            Self::MaxBuild(build) => (
                facts.build <= *build,
                format!("Only for Windows build {build} or earlier"),
            ),
            Self::Desktop => (
                !facts.has_battery,
                "For desktop PCs, because it shortens battery life and adds heat".into(),
            ),
            Self::GpuScheduling => (
                facts.gpu_scheduling,
                "The graphics driver does not support it".into(),
            ),
            Self::PowerPlan(plan) => (
                facts.power_plans.contains(plan),
                "This power plan is not on this PC".into(),
            ),
            Self::NoParkingDependentCpu => (
                !facts.cpu_needs_parking,
                "This processor relies on core parking to run games on its faster cores".into(),
            ),
            Self::NotHome => (
                !facts.home_edition,
                "Windows Home ignores this policy".into(),
            ),
        };
        (!met).then_some(reason)
    }
}
