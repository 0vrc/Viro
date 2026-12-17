//! What programs use right now.

use std::collections::HashMap;

use serde::Serialize;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
use viro_core::error::{Result, ViroError};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    /// `None` on the first reading, because use is measured between two.
    pub processor_percent: Option<f32>,
    #[cfg_attr(test, ts(type = "number"))]
    pub memory_used: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub memory_total: u64,
    pub programs: Vec<ProgramUsage>,
}

/// Every process of one program together.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ProgramUsage {
    pub name: String,
    pub processes: u32,
    pub processor_percent: f32,
    #[cfg_attr(test, ts(type = "number"))]
    pub memory: u64,
}

/// Empty until the first reading.
#[derive(Default)]
pub struct Meter(Option<System>);

impl Meter {
    pub fn read(&mut self) -> Result<Usage> {
        let has_first = self.0.is_some();
        let system = match &mut self.0 {
            Some(system) => system,
            empty => empty.insert(System::new().map_err(|error| ViroError::Unsupported {
                reason: format!("The running programs could not be read: {error}"),
            })?),
        };
        system.refresh_cpu_usage();
        system.refresh_memory();
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
        // Windows counts a program on two cores as 200 percent.
        let threads = system.cpus().len().max(1) as f32;
        let mut programs: HashMap<String, ProgramUsage> = HashMap::new();
        for (id, process) in system.processes() {
            // Process zero stands for the time when nothing runs.
            if id.as_u32() == 0 {
                continue;
            }
            let name = process.name().to_string_lossy().into_owned();
            let program = programs.entry(name.clone()).or_insert(ProgramUsage {
                name,
                processes: 0,
                processor_percent: 0.0,
                memory: 0,
            });
            program.processes += 1;
            program.processor_percent += process.cpu_usage() / threads;
            program.memory += process.memory();
        }
        let mut programs: Vec<ProgramUsage> = programs.into_values().collect();
        programs.sort_by_key(|program| std::cmp::Reverse(program.memory));
        Ok(Usage {
            processor_percent: has_first.then(|| system.global_cpu_usage()),
            memory_used: system.used_memory(),
            memory_total: system.total_memory(),
            programs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_test_is_in_the_list_and_the_first_reading_has_no_rate() {
        let mut meter = Meter::default();
        let first = meter.read().unwrap();
        assert_eq!(first.processor_percent, None);
        let own = std::env::current_exe().unwrap();
        let own = own.file_name().unwrap().to_string_lossy();
        let program = first.programs.iter().find(|one| one.name == own).unwrap();
        assert!(program.memory > 0);
        assert!(first.memory_used > 0 && first.memory_used < first.memory_total);
        assert!(meter.read().unwrap().processor_percent.is_some());
    }
}
