use viro_core::error::Result;
use viro_core::jobs::{Cleaned, Found, Jobs, Place, Tool, ToolResult};
use viro_core::measure::Capture;
use viro_core::protocol::RestorePoint;

use crate::cleanup::Cleaner;
use crate::{capture, restore_point, tools};

/// The real thing. What it removes cannot be brought back.
#[derive(Default)]
pub struct WindowsJobs(Cleaner);

impl Jobs for WindowsJobs {
    fn create_restore_point(&self) -> Result<RestorePoint> {
        restore_point::create("Before VIRO changes")
    }

    fn run_tool(&self, tool: Tool) -> Result<ToolResult> {
        tools::run(tool)
    }

    fn scan(&mut self, places: &[Place]) -> Result<Vec<Found>> {
        self.0.scan(places)
    }

    fn clean(&mut self, places: &[Place]) -> Result<Vec<Cleaned>> {
        self.0.clean(places)
    }

    fn capture(&self, seconds: u32) -> Result<Vec<Capture>> {
        capture::record(seconds)
    }
}
