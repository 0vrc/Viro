//! Finds files that can go, and removes exactly the ones it found.
//!
//! Programs without administrator access can write to some of the folders that
//! the elevated worker cleans. One could swap a folder for a link to somewhere
//! else between the scan and the removal. So each file is opened first, without
//! following links, and Windows is asked where the open file really is. Only
//! that same open file is then removed.

use std::collections::HashMap;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use viro_core::error::{Result, ViroError};
use viro_core::jobs::{Cleaned, Found, FoundFile, Place};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, CreateFileW, DELETE, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_DISPOSITION_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_NAME_NORMALIZED, FILE_READ_ATTRIBUTES, FILE_SHARE_NONE, FileDispositionInfo,
    GetFileInformationByHandle, GetFinalPathNameByHandleW, OPEN_EXISTING,
    SetFileInformationByHandle,
};
use windows::Win32::UI::Shell::{
    FOLDERID_LocalAppData, FOLDERID_LocalAppDataLow, FOLDERID_ProgramData, FOLDERID_RoamingAppData,
    FOLDERID_Windows,
};
use windows::core::{HSTRING, Owned};

use crate::process::running;
use crate::storage::known_folder;

const LISTED: usize = 50;
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// Remembers each scan, because only what a scan found may be removed.
#[derive(Default)]
pub struct Cleaner(HashMap<Place, Vec<Item>>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Item {
    /// Where the file really is, as Windows spells it.
    path: PathBuf,
    bytes: u64,
    /// In the units Windows uses. It tells whether a file changed since.
    written: u64,
    is_folder: bool,
}

/// Where a place keeps its files.
#[derive(Default)]
struct Search {
    folders: Vec<PathBuf>,
    notes: Vec<String>,
    /// Temporary files from the last day may still be needed.
    only_old: bool,
}

impl Cleaner {
    pub fn scan(&mut self, places: &[Place]) -> Result<Vec<Found>> {
        places
            .iter()
            .map(|place| {
                let search = search(*place)?;
                let mut items = Vec::new();
                let mut folders = Vec::new();
                for folder in search.folders {
                    // A missing folder has nothing to remove.
                    let Ok(root) = std::fs::canonicalize(&folder) else {
                        continue;
                    };
                    collect(&root, search.only_old, &mut items);
                    folders.push(folder.display().to_string());
                }
                let found = summary(*place, &items, folders, search.notes);
                self.0.insert(*place, items);
                Ok(found)
            })
            .collect()
    }

    pub fn clean(&mut self, places: &[Place]) -> Result<Vec<Cleaned>> {
        places
            .iter()
            .map(|place| {
                let items = self.0.remove(place).ok_or(ViroError::ChangedSinceReview)?;
                let mut cleaned = Cleaned {
                    place: *place,
                    files: 0,
                    bytes: 0,
                    kept: 0,
                };
                for item in items {
                    let removed = remove(&item);
                    match (item.is_folder, removed) {
                        // A folder goes only when it is empty, and no one counts them.
                        (true, _) => {}
                        (false, true) => {
                            cleaned.files += 1;
                            cleaned.bytes += item.bytes;
                        }
                        (false, false) => cleaned.kept += 1,
                    }
                }
                Ok(cleaned)
            })
            .collect()
    }
}

fn summary(place: Place, items: &[Item], folders: Vec<String>, notes: Vec<String>) -> Found {
    let mut files: Vec<&Item> = items.iter().filter(|item| !item.is_folder).collect();
    files.sort_by_key(|item| std::cmp::Reverse(item.bytes));
    Found {
        place,
        files: files.len() as u32,
        bytes: files.iter().map(|item| item.bytes).sum(),
        folders,
        largest: files
            .iter()
            .take(LISTED)
            .map(|item| FoundFile {
                path: plain(&item.path),
                bytes: item.bytes,
            })
            .collect(),
        notes,
    }
}

/// Without the mark that Windows puts before a resolved path.
fn plain(path: &Path) -> String {
    let path = path.display().to_string();
    path.strip_prefix(r"\\?\").unwrap_or(&path).to_owned()
}

fn search(place: Place) -> Result<Search> {
    let folders = |paths: Vec<PathBuf>| Search {
        folders: paths,
        ..Search::default()
    };
    Ok(match place {
        Place::UserTemp => Search {
            folders: vec![known_folder(&FOLDERID_LocalAppData)?.join("Temp")],
            only_old: true,
            ..Search::default()
        },
        Place::WindowsTemp => Search {
            folders: vec![known_folder(&FOLDERID_Windows)?.join("Temp")],
            only_old: true,
            ..Search::default()
        },
        Place::ShaderCaches => {
            let local = known_folder(&FOLDERID_LocalAppData)?;
            let low = known_folder(&FOLDERID_LocalAppDataLow)?;
            folders(vec![
                local.join("D3DSCache"),
                local.join(r"NVIDIA\DXCache"),
                local.join(r"NVIDIA\GLCache"),
                low.join(r"NVIDIA\PerDriverVersion\DXCache"),
                local.join(r"AMD\DxCache"),
                local.join(r"AMD\DxcCache"),
                local.join(r"AMD\VkCache"),
                low.join(r"Intel\ShaderCache"),
            ])
        }
        Place::BrowserCaches => browsers()?,
        Place::AppCaches => app_caches()?,
        Place::CrashReports => {
            let local = known_folder(&FOLDERID_LocalAppData)?;
            folders(vec![
                local.join("CrashDumps"),
                local.join(r"Microsoft\Windows\WER\ReportArchive"),
                local.join(r"Microsoft\Windows\WER\ReportQueue"),
            ])
        }
        Place::SystemCrashReports => {
            let windows = known_folder(&FOLDERID_Windows)?;
            let data = known_folder(&FOLDERID_ProgramData)?;
            folders(vec![
                windows.join("Minidump"),
                windows.join("MEMORY.DMP"),
                windows.join("LiveKernelReports"),
                data.join(r"Microsoft\Windows\WER\ReportArchive"),
                data.join(r"Microsoft\Windows\WER\ReportQueue"),
            ])
        }
        Place::UpdateDownloads => folders(vec![
            known_folder(&FOLDERID_Windows)?.join(r"SoftwareDistribution\Download"),
        ]),
    })
}

/// Only the parts that browsers rebuild by themselves.
fn browsers() -> Result<Search> {
    const CHROMIUM: [(&str, &str, &str); 4] = [
        ("Edge", "msedge.exe", r"Microsoft\Edge\User Data"),
        ("Chrome", "chrome.exe", r"Google\Chrome\User Data"),
        (
            "Brave",
            "brave.exe",
            r"BraveSoftware\Brave-Browser\User Data",
        ),
        ("Vivaldi", "vivaldi.exe", r"Vivaldi\User Data"),
    ];
    const CHROMIUM_CACHES: [&str; 3] = [r"Cache\Cache_Data", "Code Cache", "GPUCache"];
    let local = known_folder(&FOLDERID_LocalAppData)?;
    let running = running()?;
    let mut search = Search::default();
    let mut add = |name: &str, program: &str, profiles: &Path, caches: &[&str]| {
        let Ok(profiles) = std::fs::read_dir(profiles) else {
            return;
        };
        if running.iter().any(|one| one.eq_ignore_ascii_case(program)) {
            search
                .notes
                .push(format!("{name} is open, so its cache is left out."));
            return;
        }
        for profile in profiles.flatten() {
            let present = caches.iter().map(|cache| profile.path().join(cache));
            search.folders.extend(present.filter(|path| path.is_dir()));
        }
    };
    for (name, program, folder) in CHROMIUM {
        add(name, program, &local.join(folder), &CHROMIUM_CACHES);
    }
    let firefox = local.join(r"Mozilla\Firefox\Profiles");
    add("Firefox", "firefox.exe", &firefox, &["cache2"]);
    Ok(search)
}

/// The cache folders of Chromium-based apps. Newer versions keep them one
/// folder lower, under `Default`. Cookies and local storage are left alone.
fn chromium_caches(root: &Path) -> Vec<PathBuf> {
    const CACHES: [&str; 3] = [r"Cache\Cache_Data", "Code Cache", "GPUCache"];
    [root.to_owned(), root.join("Default")]
        .iter()
        .flat_map(|base| CACHES.iter().map(move |cache| base.join(cache)))
        .filter(|path| path.is_dir())
        .collect()
}

/// Discord and Steam draw their windows with Chromium and rebuild these caches.
fn app_caches() -> Result<Search> {
    let roaming = known_folder(&FOLDERID_RoamingAppData)?;
    let local = known_folder(&FOLDERID_LocalAppData)?;
    let apps = [
        ("Discord", "discord.exe", roaming.join("discord")),
        ("Discord PTB", "discordptb.exe", roaming.join("discordptb")),
        (
            "Discord Canary",
            "discordcanary.exe",
            roaming.join("discordcanary"),
        ),
        ("Steam", "steam.exe", local.join(r"Steam\htmlcache")),
    ];
    let running = running()?;
    let mut search = Search::default();
    for (name, program, root) in apps {
        let caches = chromium_caches(&root);
        if caches.is_empty() {
            continue;
        }
        if running.iter().any(|one| one.eq_ignore_ascii_case(program)) {
            search
                .notes
                .push(format!("{name} is open, so its cache is left out."));
            continue;
        }
        search.folders.extend(caches);
    }
    Ok(search)
}

/// Lists what is under a path, deepest first, and never goes through a link.
fn collect(path: &Path, only_old: bool, items: &mut Vec<Item>) {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return;
    };
    if metadata.is_file() {
        items.extend(item(path.to_owned(), &metadata, only_old));
        return;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
            continue;
        }
        if metadata.is_dir() {
            collect(&entry.path(), only_old, items);
        }
        items.extend(item(entry.path(), &metadata, only_old));
    }
}

fn item(path: PathBuf, metadata: &std::fs::Metadata, only_old: bool) -> Option<Item> {
    let is_recent = metadata
        .modified()
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_none_or(|age| age < DAY);
    if only_old && is_recent {
        return None;
    }
    let is_folder = metadata.is_dir();
    Some(Item {
        path,
        bytes: if is_folder { 0 } else { metadata.file_size() },
        written: metadata.last_write_time(),
        is_folder,
    })
}

/// True when the file is gone. Anything in use, moved or changed stays.
fn remove(item: &Item) -> bool {
    // SAFETY: the path outlives the call, and the handle is closed on return.
    let file = unsafe {
        CreateFileW(
            &HSTRING::from(item.path.as_path()),
            DELETE.0 | FILE_READ_ATTRIBUTES.0,
            FILE_SHARE_NONE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
        .map(|file| Owned::new(file))
    };
    let Ok(file) = file else {
        return false;
    };
    if !is_where(*file, &item.path) || !is_unchanged(*file, item) {
        return false;
    }
    let information = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: the structure and its size match the class that is named.
    unsafe {
        SetFileInformationByHandle(
            *file,
            FileDispositionInfo,
            (&raw const information).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    }
    .is_ok()
}

fn is_where(file: HANDLE, expected: &Path) -> bool {
    let mut buffer = vec![0; 32_768];
    // SAFETY: the handle is open and the buffer outlives the call.
    let length = unsafe { GetFinalPathNameByHandleW(file, &mut buffer, FILE_NAME_NORMALIZED) };
    let Some(path) = buffer
        .get(..length as usize)
        .filter(|path| !path.is_empty())
    else {
        return false;
    };
    // The scan resolved its root, so both spell the path the same way.
    String::from_utf16_lossy(path).eq_ignore_ascii_case(&expected.display().to_string())
}

fn is_unchanged(file: HANDLE, item: &Item) -> bool {
    let mut now = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the handle is open and the output outlives the call.
    if unsafe { GetFileInformationByHandle(file, &mut now) }.is_err() {
        return false;
    }
    if now.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
        return false;
    }
    let bytes = u64::from(now.nFileSizeHigh) << 32 | u64::from(now.nFileSizeLow);
    let written = u64::from(now.ftLastWriteTime.dwHighDateTime) << 32
        | u64::from(now.ftLastWriteTime.dwLowDateTime);
    // Removing the files inside a folder changes the folder's own time.
    item.is_folder || (bytes, written) == (item.bytes, item.written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("viro-cleanup-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(fs::canonicalize(path).unwrap())
        }

        fn file(&self, path: &str, text: &str) -> PathBuf {
            let path = self.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, text).unwrap();
            path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn junction(link: &Path, target: &Path) {
        let made = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([plain(link), plain(target)])
            .output()
            .unwrap();
        assert!(made.status.success());
    }

    fn scan(root: &Path, only_old: bool) -> Vec<Item> {
        let mut items = Vec::new();
        collect(root, only_old, &mut items);
        items
    }

    #[test]
    fn exactly_the_listed_files_and_empty_folders_go() {
        let scratch = Scratch::new("exact");
        scratch.file(r"root\a\one.txt", "one");
        scratch.file(r"root\two.txt", "two");
        let root = scratch.0.join("root");
        let items = scan(&root, false);
        assert_eq!(items.len(), 3);
        let late = scratch.file(r"root\late.txt", "made after the scan");
        assert!(items.iter().all(remove));
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        assert!(late.exists());
    }

    #[test]
    fn a_scan_never_goes_through_a_link() {
        let scratch = Scratch::new("link");
        let precious = scratch.file(r"outside\precious.txt", "keep");
        fs::create_dir_all(scratch.0.join("root")).unwrap();
        junction(&scratch.0.join(r"root\link"), precious.parent().unwrap());
        assert!(scan(&scratch.0.join("root"), false).is_empty());
    }

    #[test]
    fn a_folder_swapped_for_a_link_after_the_scan_protects_the_other_side() {
        let scratch = Scratch::new("swap");
        let decoy = scratch.file(r"root\folder\precious.txt", "keep");
        let precious = scratch.file(r"outside\precious.txt", "keep");
        // Same name, size and time, so only the real location differs.
        let time = fs::metadata(&decoy).unwrap().modified().unwrap();
        fs::File::options()
            .write(true)
            .open(&precious)
            .unwrap()
            .set_modified(time)
            .unwrap();
        let items = scan(&scratch.0.join("root"), false);
        fs::remove_dir_all(scratch.0.join(r"root\folder")).unwrap();
        junction(&scratch.0.join(r"root\folder"), precious.parent().unwrap());
        assert!(decoy.exists(), "the link leads to the other file");
        assert!(!items.iter().any(remove));
        assert!(precious.exists());
    }

    #[test]
    fn changed_and_open_files_stay() {
        let scratch = Scratch::new("busy");
        let changed = scratch.file("root/changed.txt", "before");
        let open = scratch.file("root/open.txt", "open");
        let items = scan(&scratch.0.join("root"), false);
        fs::write(&changed, "longer than before").unwrap();
        let _held = fs::File::open(&open).unwrap();
        assert!(!items.iter().any(remove));
        assert!(changed.exists() && open.exists());
    }

    #[test]
    fn recent_temporary_files_are_not_listed() {
        let scratch = Scratch::new("recent");
        scratch.file("new.txt", "new");
        let old = scratch.file("old.txt", "old");
        fs::File::options()
            .write(true)
            .open(&old)
            .unwrap()
            .set_modified(SystemTime::now() - 2 * DAY)
            .unwrap();
        let items = scan(&scratch.0, true);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].path, old);
    }

    #[test]
    fn nothing_is_removed_without_a_scan() {
        assert_eq!(
            Cleaner::default().clean(&[Place::UserTemp]),
            Err(ViroError::ChangedSinceReview)
        );
    }

    #[test]
    fn app_caches_leave_cookies_and_find_both_layouts() {
        let scratch = Scratch::new("apps");
        scratch.file(r"app\Cache\Cache_Data\one", "one");
        scratch.file(r"app\Default\GPUCache\two", "two");
        scratch.file(r"app\Cookies", "keep");
        scratch.file(r"app\Local Storage\three", "keep");
        let app = scratch.0.join("app");
        assert_eq!(
            chromium_caches(&app),
            [app.join(r"Cache\Cache_Data"), app.join(r"Default\GPUCache")]
        );
    }
}
