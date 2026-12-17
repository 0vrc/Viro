//! Work that cannot be undone. It is kept apart from tweaks, so nothing here can
//! be mistaken for a change that VIRO is able to put back.

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::measure::Capture;
use crate::protocol::RestorePoint;
use crate::resource::Scope;

/// What the elevated worker can do beyond changing settings.
pub trait Jobs {
    fn create_restore_point(&self) -> Result<RestorePoint>;
    fn run_tool(&self, tool: Tool) -> Result<ToolResult>;
    /// Looks for files that can go, and remembers exactly what it found.
    fn scan(&mut self, places: &[Place]) -> Result<Vec<Found>>;
    /// Removes only what the last scan of these places found.
    fn clean(&mut self, places: &[Place]) -> Result<Vec<Cleaned>>;
    /// Records the frames of every program for a while.
    fn capture(&self, seconds: u32) -> Result<Vec<Capture>>;
}

impl<T: Jobs + ?Sized> Jobs for Box<T> {
    fn create_restore_point(&self) -> Result<RestorePoint> {
        (**self).create_restore_point()
    }

    fn run_tool(&self, tool: Tool) -> Result<ToolResult> {
        (**self).run_tool(tool)
    }

    fn scan(&mut self, places: &[Place]) -> Result<Vec<Found>> {
        (**self).scan(places)
    }

    fn clean(&mut self, places: &[Place]) -> Result<Vec<Cleaned>> {
        (**self).clean(places)
    }

    fn capture(&self, seconds: u32) -> Result<Vec<Capture>> {
        (**self).capture(seconds)
    }
}

/// Repair tools that are part of Windows. Each runs with fixed arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Tool {
    RestartExplorer,
    FlushDns,
    CheckFiles,
    RepairImage,
    ScanDisk,
    OptimizeDrives,
    CleanComponents,
    ResetNetwork,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct ToolInfo {
    pub tool: Tool,
    pub title: &'static str,
    pub detail: &'static str,
    /// What it costs, including how long it takes.
    pub cost: &'static str,
    /// What Windows runs, shown as it is.
    pub command: &'static str,
    pub administrator: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ToolResult {
    pub succeeded: bool,
    pub needs_restart: bool,
    /// The last lines Windows printed, in the language of this PC.
    pub output: Vec<String>,
}

pub const TOOLS: &[ToolInfo] = &[
    ToolInfo {
        tool: Tool::RestartExplorer,
        title: "Restart Explorer",
        detail: "Closes and reopens the taskbar, the desktop and folder windows.",
        cost: "Open folder windows close. Other programs keep running.",
        command: "explorer.exe",
        administrator: false,
    },
    ToolInfo {
        tool: Tool::FlushDns,
        title: "Clear the DNS cache",
        detail: "Makes Windows look up website addresses again. Helps when a site moved.",
        cost: "Takes a second.",
        command: "ipconfig /flushdns",
        administrator: false,
    },
    ToolInfo {
        tool: Tool::CheckFiles,
        title: "Check Windows files",
        detail: "Compares protected Windows files with good copies and replaces damaged ones.",
        cost: "Takes 5 to 20 minutes.",
        command: "sfc /scannow",
        administrator: true,
    },
    ToolInfo {
        tool: Tool::RepairImage,
        title: "Repair the Windows image",
        detail: "Repairs the good copies that the file check uses. Run it when the file check fails.",
        cost: "Takes 5 to 30 minutes and may download files from Microsoft.",
        command: "dism /online /cleanup-image /restorehealth",
        administrator: true,
    },
    ToolInfo {
        tool: Tool::ScanDisk,
        title: "Scan the Windows drive",
        detail: "Looks for file system errors while Windows keeps running.",
        cost: "Takes a few minutes. Errors it cannot fix now are fixed at the next restart.",
        command: "chkdsk /scan",
        administrator: true,
    },
    ToolInfo {
        tool: Tool::OptimizeDrives,
        title: "Optimize drives",
        detail: "Trims SSDs and defragments hard disks. Windows does this every week by itself.",
        cost: "Seconds on an SSD, hours on a full hard disk.",
        command: "defrag /c /o",
        administrator: true,
    },
    ToolInfo {
        tool: Tool::CleanComponents,
        title: "Remove replaced updates",
        detail: "Deletes old versions of Windows files that updates have replaced.",
        cost: "Takes 5 to 30 minutes. Updates already installed may no longer be removable.",
        command: "dism /online /cleanup-image /startcomponentcleanup",
        administrator: true,
    },
    ToolInfo {
        tool: Tool::ResetNetwork,
        title: "Reset network sockets",
        detail: "Removes extensions that programs added to Windows networking. Helps when no site loads.",
        cost: "Needs a restart. Some VPN and antivirus programs must be installed again.",
        command: "netsh winsock reset",
        administrator: true,
    },
];

impl Tool {
    pub fn info(self) -> &'static ToolInfo {
        TOOLS
            .iter()
            .find(|info| info.tool == self)
            .expect("a test checks that every tool is listed")
    }
}

/// Places that hold files Windows and programs can make again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Place {
    UserTemp,
    ShaderCaches,
    BrowserCaches,
    AppCaches,
    CrashReports,
    WindowsTemp,
    SystemCrashReports,
    UpdateDownloads,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct PlaceInfo {
    pub place: Place,
    pub title: &'static str,
    pub detail: &'static str,
    pub cost: &'static str,
    pub administrator: bool,
    /// Selected after a scan. Only for files nothing needs again.
    pub suggested: bool,
}

pub const PLACES: &[PlaceInfo] = &[
    PlaceInfo {
        place: Place::UserTemp,
        title: "Your temporary files",
        detail: "Leftovers from installers and programs. Anything from the last day is kept.",
        cost: "Nothing you will notice.",
        administrator: false,
        suggested: true,
    },
    PlaceInfo {
        place: Place::ShaderCaches,
        title: "Graphics shader caches",
        detail: "Shaders that DirectX and the graphics driver saved. Clearing them can fix graphics glitches.",
        cost: "Games stutter the first time you play them again, until the cache is rebuilt.",
        administrator: false,
        suggested: false,
    },
    PlaceInfo {
        place: Place::BrowserCaches,
        title: "Browser caches",
        detail: "Saved copies of pages and pictures. Passwords, cookies and history are kept.",
        cost: "Websites load slower once. Close your browsers first, because VIRO skips open ones.",
        administrator: false,
        suggested: false,
    },
    PlaceInfo {
        place: Place::AppCaches,
        title: "Discord and Steam caches",
        detail: "Saved web pages, pictures and compiled code of Discord and of Steam's store and overlay. Messages, settings and games are kept.",
        cost: "Both load slower once. Close them first, because VIRO skips open ones.",
        administrator: false,
        suggested: false,
    },
    PlaceInfo {
        place: Place::CrashReports,
        title: "Your crash reports",
        detail: "Reports and memory copies that Windows saved when a program crashed.",
        cost: "Support staff may ask for these if you are solving a crash.",
        administrator: false,
        suggested: false,
    },
    PlaceInfo {
        place: Place::WindowsTemp,
        title: "Windows temporary files",
        detail: "Leftovers from Windows and system programs. Anything from the last day is kept.",
        cost: "Nothing you will notice.",
        administrator: true,
        suggested: true,
    },
    PlaceInfo {
        place: Place::SystemCrashReports,
        title: "Windows crash reports",
        detail: "Memory copies from blue screens, which can be several gigabytes.",
        cost: "Needed to find the cause of a blue screen.",
        administrator: true,
        suggested: false,
    },
    PlaceInfo {
        place: Place::UpdateDownloads,
        title: "Downloaded updates",
        detail: "Installation files that Windows Update keeps after it is done.",
        cost: "Updates that are waiting to install are downloaded again.",
        administrator: true,
        suggested: false,
    },
];

impl Place {
    pub fn info(self) -> &'static PlaceInfo {
        PLACES
            .iter()
            .find(|info| info.place == self)
            .expect("a test checks that every place is listed")
    }

    pub fn scope(self) -> Scope {
        if self.info().administrator {
            Scope::Machine
        } else {
            Scope::User
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Found {
    pub place: Place,
    pub files: u32,
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub bytes: u64,
    /// The folders that were searched.
    pub folders: Vec<String>,
    /// The largest files, biggest first.
    pub largest: Vec<FoundFile>,
    /// Why something was left out, such as an open browser.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct FoundFile {
    pub path: String,
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Cleaned {
    pub place: Place,
    pub files: u32,
    #[cfg_attr(feature = "typescript", ts(type = "number"))]
    pub bytes: u64,
    /// Files that are in use, or that changed after the scan.
    pub kept: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_and_place_is_listed_once() {
        use Place::*;
        use Tool::*;
        for tool in [
            RestartExplorer,
            FlushDns,
            CheckFiles,
            RepairImage,
            ScanDisk,
            OptimizeDrives,
            CleanComponents,
            ResetNetwork,
        ] {
            assert_eq!(tool.info().tool, tool);
        }
        for place in [
            UserTemp,
            ShaderCaches,
            BrowserCaches,
            AppCaches,
            CrashReports,
            WindowsTemp,
            SystemCrashReports,
            UpdateDownloads,
        ] {
            assert_eq!(place.info().place, place);
        }
        assert_eq!((TOOLS.len(), PLACES.len()), (8, 8));
    }

    #[test]
    fn only_leftovers_are_suggested() {
        let suggested: Vec<Place> = PLACES
            .iter()
            .filter(|info| info.suggested)
            .map(|info| info.place)
            .collect();
        assert_eq!(suggested, [Place::UserTemp, Place::WindowsTemp]);
    }
}
