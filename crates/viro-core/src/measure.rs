//! Turns PresentMon's list of frames into numbers worth comparing.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::{Result, ViroError};

/// What one program drew while VIRO recorded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Capture {
    pub program: String,
    pub frames: u32,
    pub average_fps: f64,
    /// The average rate during the slowest one percent of frames.
    pub low_fps: f64,
    pub median_ms: f64,
    /// The longest frame in each slice of the recording, for a chart.
    pub slowest_ms: Vec<f64>,
}

const SLICES: usize = 200;
/// Fewer frames than this say nothing about the slowest one percent.
const MIN_FRAMES: usize = 200;

/// Reads PresentMon's table. Programs with the most frames come first.
pub fn captures(table: &str) -> Result<Vec<Capture>> {
    let mut rows = table.trim_start_matches('\u{feff}').lines();
    let header: Vec<&str> = rows.next().unwrap_or_default().trim().split(',').collect();
    let column = |name: &str| {
        header
            .iter()
            .position(|column| *column == name)
            .ok_or_else(|| ViroError::Unsupported {
                reason: "PresentMon did not record anything".into(),
            })
    };
    let (program, process) = (column("Application")?, column("ProcessID")?);
    let (chain, time) = (column("SwapChainAddress")?, column("MsBetweenPresents")?);

    // A program can draw to several places at once, such as an overlay.
    let mut drawn: HashMap<(&str, &str, &str), Vec<f64>> = HashMap::new();
    for row in rows {
        let cells: Vec<&str> = row.trim().split(',').collect();
        if cells.len() != header.len() {
            continue;
        }
        if let Ok(time) = cells[time].parse::<f64>()
            && time > 0.0
        {
            drawn
                .entry((cells[program], cells[process], cells[chain]))
                .or_default()
                .push(time);
        }
    }
    let mut captures: Vec<Capture> = drawn
        .into_iter()
        .filter(|((program, ..), times)| {
            times.len() >= MIN_FRAMES && !program.eq_ignore_ascii_case("dwm.exe")
        })
        .map(|((program, ..), times)| summary(program, &times))
        .collect();
    captures.sort_by(|a, b| {
        (b.frames, &a.program)
            .partial_cmp(&(a.frames, &b.program))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(captures)
}

fn summary(program: &str, times: &[f64]) -> Capture {
    let mut sorted = times.to_vec();
    sorted.sort_by(f64::total_cmp);
    let total: f64 = times.iter().sum();
    let slowest = &sorted[sorted.len() - sorted.len().div_ceil(100)..];
    let slowest_mean = slowest.iter().sum::<f64>() / slowest.len() as f64;
    Capture {
        program: program.to_owned(),
        frames: times.len() as u32,
        average_fps: 1000.0 * times.len() as f64 / total,
        low_fps: 1000.0 / slowest_mean,
        median_ms: sorted[sorted.len() / 2],
        slowest_ms: slices(times, total),
    }
}

fn slices(times: &[f64], total: f64) -> Vec<f64> {
    let mut slices = vec![0f64; SLICES];
    let mut elapsed = 0.0;
    for time in times {
        let slice = ((elapsed / total) * SLICES as f64) as usize;
        let slice = &mut slices[slice.min(SLICES - 1)];
        *slice = slice.max(*time);
        elapsed += time;
    }
    slices
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "Application,ProcessID,SwapChainAddress,MsBetweenPresents";

    fn table(rows: &[(&str, &str, f64, usize)]) -> String {
        let mut table = format!("\u{feff}{HEADER}\r\n");
        for (program, chain, time, count) in rows {
            for _ in 0..*count {
                table += &format!("{program},7,{chain},{time}\r\n");
            }
        }
        table
    }

    #[test]
    fn rates_follow_from_frame_times() {
        // 990 frames of 10 ms and 10 of 50 ms. The slowest one percent is the ten.
        let captures = captures(&table(&[
            ("game.exe", "A", 10.0, 990),
            ("game.exe", "A", 50.0, 10),
        ]))
        .unwrap();
        assert_eq!(captures.len(), 1);
        let capture = &captures[0];
        assert_eq!(capture.frames, 1000);
        assert!((capture.average_fps - 96.154).abs() < 0.001);
        assert!((capture.low_fps - 20.0).abs() < 0.001);
        assert_eq!(capture.median_ms, 10.0);
        assert_eq!(capture.slowest_ms.len(), SLICES);
        assert_eq!(capture.slowest_ms[0], 10.0);
        assert_eq!(capture.slowest_ms[SLICES - 1], 50.0);
    }

    #[test]
    fn the_desktop_and_short_bursts_are_left_out() {
        let captures = captures(&table(&[
            ("dwm.exe", "A", 5.0, 900),
            ("overlay.exe", "A", 16.0, 20),
            ("game.exe", "A", 8.0, 300),
            ("game.exe", "B", 8.0, 400),
        ]))
        .unwrap();
        let frames: Vec<u32> = captures.iter().map(|capture| capture.frames).collect();
        assert_eq!(frames, [400, 300]);
    }

    #[test]
    fn damaged_rows_are_skipped_and_a_missing_table_is_an_error() {
        let mut text = table(&[("game.exe", "A", 8.0, 300)]);
        text += "game.exe,7,A\r\ngame.exe,7,A,NA\r\n";
        assert_eq!(captures(&text).unwrap()[0].frames, 300);
        assert!(captures("error: access denied").is_err());
    }
}
