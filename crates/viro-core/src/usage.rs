//! What programs use, worked out from two readings.

use std::collections::HashMap;

use serde::Serialize;

/// One process at one moment. Times count up in steps of 100 nanoseconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    pub id: u32,
    /// Ids are used again, so the start time tells two processes apart.
    pub started: u64,
    pub name: String,
    pub busy: u64,
    pub memory: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub processes: Vec<Process>,
    /// The time of all processor threads together, and the part spent idle.
    pub time: u64,
    pub idle: u64,
    pub memory_used: u64,
    pub memory_total: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    /// `None` on the first reading, because use is measured between two.
    pub processor_percent: Option<f64>,
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub memory_used: u64,
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub memory_total: u64,
    pub programs: Vec<ProgramUsage>,
}

/// Every process of one program together.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ProgramUsage {
    pub name: String,
    pub processes: u32,
    /// Of all processor threads together, as Task Manager counts.
    pub processor_percent: f64,
    /// Memory that no other program shares.
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub memory: u64,
}

pub fn usage(before: Option<&Snapshot>, now: &Snapshot) -> Usage {
    let passed = before.map_or(0, |before| now.time.saturating_sub(before.time));
    let percent = |part: u64| {
        if passed == 0 {
            0.0
        } else {
            (part as f64 / passed as f64 * 100.0).min(100.0)
        }
    };
    let earlier: HashMap<(u32, u64), u64> = before
        .iter()
        .flat_map(|before| &before.processes)
        .map(|process| ((process.id, process.started), process.busy))
        .collect();

    let mut programs: HashMap<&str, (u32, u64, u64)> = HashMap::new();
    for process in &now.processes {
        let (count, busy, memory) = programs.entry(&process.name).or_default();
        let since = earlier.get(&(process.id, process.started)).unwrap_or(&0);
        *count += 1;
        *busy += process.busy.saturating_sub(*since);
        *memory += process.memory;
    }
    let mut programs: Vec<ProgramUsage> = programs
        .into_iter()
        .map(|(name, (processes, busy, memory))| ProgramUsage {
            name: name.to_owned(),
            processes,
            processor_percent: percent(busy),
            memory,
        })
        .collect();
    programs.sort_by(|a, b| (b.memory, &a.name).cmp(&(a.memory, &b.name)));
    Usage {
        processor_percent: before
            .filter(|_| passed > 0)
            .map(|before| 100.0 - percent(now.idle.saturating_sub(before.idle))),
        memory_used: now.memory_used,
        memory_total: now.memory_total,
        programs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(id: u32, started: u64, name: &str, busy: u64, memory: u64) -> Process {
        Process {
            id,
            started,
            name: name.into(),
            busy,
            memory,
        }
    }

    fn snapshot(time: u64, idle: u64, processes: Vec<Process>) -> Snapshot {
        Snapshot {
            processes,
            time,
            idle,
            memory_used: 4,
            memory_total: 16,
        }
    }

    #[test]
    fn use_is_the_difference_between_two_readings() {
        let before = snapshot(
            1000,
            500,
            vec![
                process(4, 1, "game.exe", 300, 10),
                process(5, 1, "game.exe", 100, 20),
            ],
        );
        let now = snapshot(
            2000,
            1100,
            vec![
                process(4, 1, "game.exe", 500, 10),
                process(5, 1, "game.exe", 200, 20),
                // The id of a process that ended, used again by another.
                process(6, 9, "new.exe", 50, 40),
            ],
        );
        let usage = usage(Some(&before), &now);
        assert_eq!(usage.processor_percent, Some(40.0));
        let found: Vec<_> = usage
            .programs
            .iter()
            .map(|one| {
                (
                    one.name.as_str(),
                    one.processes,
                    one.processor_percent,
                    one.memory,
                )
            })
            .collect();
        assert_eq!(found, [("new.exe", 1, 5.0, 40), ("game.exe", 2, 30.0, 30)]);
    }

    #[test]
    fn the_first_reading_has_memory_but_no_rate() {
        let now = snapshot(2000, 1100, vec![process(4, 1, "game.exe", 500, 10)]);
        let usage = usage(None, &now);
        assert_eq!(usage.processor_percent, None);
        assert_eq!(usage.programs[0].processor_percent, 0.0);
        assert_eq!(usage.programs[0].memory, 10);
    }
}
