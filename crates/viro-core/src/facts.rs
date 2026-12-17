/// What VIRO needs to know about this PC to decide which tweaks apply.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    pub build: u32,
    pub has_battery: bool,
    pub gpu_scheduling: bool,
    pub cpu_needs_parking: bool,
    pub home_edition: bool,
    pub power_plans: Vec<u128>,
}

/// AMD desktop chips with the larger cache on only one of two core groups park
/// the other group during games. Forcing every core awake defeats that.
pub fn cpu_needs_parking(name: &str) -> bool {
    ["7900X3D", "7950X3D", "9900X3D", "9950X3D"]
        .iter()
        .any(|model| name.contains(model))
}

#[cfg(test)]
mod tests {
    use super::cpu_needs_parking;

    #[test]
    fn only_dual_group_x3d_chips_need_parking() {
        assert!(cpu_needs_parking("AMD Ryzen 9 7950X3D 16-Core Processor"));
        assert!(!cpu_needs_parking("AMD Ryzen 7 7800X3D 8-Core Processor"));
        assert!(!cpu_needs_parking("13th Gen Intel(R) Core(TM) i5-13450HX"));
    }
}
