//! Proves that each memory call does what it says. It cleans the memory of the
//! machine it runs on, so it runs only where `VIRO_DISPOSABLE_MACHINE` is set to
//! 1, and it needs administrator access.
//!
//! `cargo test -p viro-windows --test memory -- --ignored --nocapture`

use std::ffi::c_void;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use viro_core::memory::Area;
use viro_windows::memory;
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::FILE_FLAG_NO_BUFFERING;
use windows::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_READ, MEM_COMMIT, MEM_RELEASE, MapViewOfFile, PAGE_READONLY,
    PAGE_READWRITE, UnmapViewOfFile, VirtualAlloc, VirtualFree, VirtualUnlock,
};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::{
    GetCurrentThread, MEMORY_PRIORITY, MEMORY_PRIORITY_INFORMATION, MEMORY_PRIORITY_NORMAL,
    SetThreadInformation, ThreadMemoryPriority,
};
use windows::core::Owned;

const MB: u64 = 1024 * 1024;
const BYTES: usize = 200 * MB as usize;
/// What a preparation must add at least for its effect to mean something.
const ENOUGH: u64 = 100 * MB;
const PAGE: usize = 4096;
/// Says what the second mode of this program does with its memory.
const CHILD: &str = "VIRO_MEMORY_CHILD";

/// Private memory, filled so that it does not compress.
struct Block(*mut c_void);

impl Block {
    fn filled() -> Self {
        // SAFETY: asks for new pages and touches no existing ones.
        let start = unsafe { VirtualAlloc(None, BYTES, MEM_COMMIT, PAGE_READWRITE) };
        assert!(!start.is_null(), "no memory");
        // SAFETY: the pages were just committed, are aligned and belong to us.
        let words = unsafe { std::slice::from_raw_parts_mut(start.cast::<u64>(), BYTES / 8) };
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        for word in words {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            *word = seed;
        }
        Self(start)
    }

    fn bytes(&self) -> &[u8] {
        // SAFETY: `filled` committed and wrote this many bytes.
        unsafe { std::slice::from_raw_parts(self.0.cast(), BYTES) }
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        // SAFETY: allocated by `filled` and not used after this.
        let _ = unsafe { VirtualFree(self.0, 0, MEM_RELEASE) };
    }
}

/// The second mode. In a normal run of the tests it does nothing.
#[test]
fn child() {
    let Ok(mode) = std::env::var(CHILD) else {
        return;
    };
    let block = Block::filled();
    if mode == "give back" {
        // Unlocking pages that are not locked takes them out of the working set,
        // so they wait on the modified list. It reports that as a failure.
        // SAFETY: the range is the block.
        let _ = unsafe { VirtualUnlock(block.0, BYTES) };
    }
    println!("\nready");
    // Ends when the test closes the pipe.
    let _ = std::io::stdin().read_to_end(&mut Vec::new());
}

struct Holder(Child);

impl Holder {
    fn start(mode: &str) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["child", "--exact", "--nocapture"])
            .env(CHILD, mode)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.as_mut().unwrap()).lines();
        assert!(
            lines.any(|line| line.unwrap() == "ready"),
            "the child ended early"
        );
        Self(child)
    }

    fn working_set(&self) -> u64 {
        let mut counters = PROCESS_MEMORY_COUNTERS::default();
        // SAFETY: the handle is open while the child lives in `self`, and the
        // structure is valid for writes of the given size.
        unsafe {
            GetProcessMemoryInfo(
                HANDLE(self.0.as_raw_handle()),
                &mut counters,
                size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            )
        }
        .unwrap();
        counters.WorkingSetSize as u64
    }
}

impl Drop for Holder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct TempFile(PathBuf);

impl TempFile {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let name = format!("viro-memory-{}-{next}.tmp", std::process::id());
        Self(std::env::temp_dir().join(name))
    }

    /// Written past the cache, so that none of it is in memory yet.
    fn on_disk() -> Self {
        let file = Self::new();
        let block = Block::filled();
        File::options()
            .write(true)
            .create_new(true)
            .custom_flags(FILE_FLAG_NO_BUFFERING.0)
            .open(&file.0)
            .unwrap()
            .write_all(block.bytes())
            .unwrap();
        file
    }

    /// Written to the cache and not flushed.
    fn waiting() -> Self {
        let file = Self::new();
        let mut open = File::create_new(&file.0).unwrap();
        // One write of the whole block mostly goes straight to the drive.
        for chunk in Block::filled().bytes().chunks(MB as usize) {
            open.write_all(chunk).unwrap();
        }
        file
    }

    /// Read the ordinary way, through the cache of Windows.
    fn cached() -> Self {
        let file = Self::on_disk();
        let mut open = File::open(&file.0).unwrap();
        let mut chunk = vec![0; MB as usize];
        while open.read(&mut chunk).unwrap() > 0 {}
        file
    }

    /// Mapped, touched and unmapped, which leaves its pages on the standby list
    /// with the memory priority of the thread that touched them.
    fn on_standby(priority: MEMORY_PRIORITY) -> Self {
        let file = Self::on_disk();
        let open = File::open(&file.0).unwrap();
        // The priority ends with the thread.
        std::thread::scope(|scope| {
            scope.spawn(|| touch(&open, priority));
        });
        file
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn touch(file: &File, priority: MEMORY_PRIORITY) {
    let information = MEMORY_PRIORITY_INFORMATION {
        MemoryPriority: priority,
    };
    // SAFETY: the pointer and size describe `information`, the file stays open,
    // and every read is inside the view, which is as long as the file.
    unsafe {
        SetThreadInformation(
            GetCurrentThread(),
            ThreadMemoryPriority,
            (&raw const information).cast(),
            size_of::<MEMORY_PRIORITY_INFORMATION>() as u32,
        )
        .unwrap();
        let mapping = CreateFileMappingW(
            HANDLE(file.as_raw_handle()),
            None,
            PAGE_READONLY,
            0,
            0,
            None,
        )
        .unwrap();
        let mapping = Owned::new(mapping);
        let view = MapViewOfFile(*mapping, FILE_MAP_READ, 0, 0, 0);
        assert!(!view.Value.is_null(), "the file was not mapped");
        for offset in (0..BYTES).step_by(PAGE) {
            view.Value.cast::<u8>().add(offset).read_volatile();
        }
        UnmapViewOfFile(view).unwrap();
    }
}

/// The standby list of priority 0, which VIRO does not read by itself.
fn lowest_standby() -> u64 {
    // Class 80 is a row of page counts. The eight standby lists start at the sixth.
    let mut pages = [0u64; 22];
    // SAFETY: the array is valid for writes of the given size.
    unsafe {
        NtQuerySystemInformation(
            SYSTEM_INFORMATION_CLASS(80),
            pages.as_mut_ptr().cast(),
            size_of_val(&pages) as u32,
            &mut 0,
        )
    }
    .ok()
    .unwrap();
    pages[5] * PAGE as u64
}

fn system_cache() -> u64 {
    #[derive(serde::Deserialize)]
    #[serde(rename = "Win32_PerfRawData_PerfOS_Memory")]
    #[serde(rename_all = "PascalCase")]
    struct Counters {
        system_cache_resident_bytes: u64,
    }
    let counters: Vec<Counters> = wmi::WMIConnection::new().unwrap().query().unwrap();
    counters[0].system_cache_resident_bytes
}

fn dirty_cache() -> u64 {
    #[derive(serde::Deserialize)]
    #[serde(rename = "Win32_PerfRawData_PerfOS_Cache")]
    #[serde(rename_all = "PascalCase")]
    struct Counters {
        dirty_pages: u64,
    }
    let counters: Vec<Counters> = wmi::WMIConnection::new().unwrap().query().unwrap();
    counters[0].dirty_pages * PAGE as u64
}

fn modified() -> u64 {
    memory::read().unwrap().modified
}

fn standby() -> u64 {
    memory::read().unwrap().standby
}

fn empty(area: Area) -> Result<(), String> {
    match memory::empty(&[area]).remove(0).problem {
        None => Ok(()),
        Some(problem) => Err(format!("{area:?}: {problem}")),
    }
}

/// Emptying must at least halve the number. Windows moves these numbers by
/// itself, so one bad attempt proves nothing and there are three.
fn prove<T>(
    area: Area,
    enough: u64,
    prepare: impl Fn() -> T,
    number: impl Fn(&T) -> u64,
) -> Result<(), String> {
    for attempt in 1..=3 {
        let prepared = prepare();
        let before = number(&prepared);
        empty(area)?;
        let after = number(&prepared);
        println!(
            "{area:?}, attempt {attempt}: {} MB before, {} MB after",
            before / MB,
            after / MB
        );
        if before >= enough && after < before / 2 {
            return Ok(());
        }
    }
    Err(format!("{area:?}: emptying did not halve the number"))
}

/// Windows lets no program make pages without priority, so this can only use
/// the ones it finds. It runs first, before anything purges them.
fn low_priority() -> Result<(), String> {
    // Pages of normal priority, which must stay.
    let _file = TempFile::on_standby(MEMORY_PRIORITY_NORMAL);
    let rest = || standby().saturating_sub(lowest_standby());
    let (lowest_before, rest_before) = (lowest_standby(), rest());
    empty(Area::LowPriorityStandbyList)?;
    let (lowest, kept) = (lowest_standby(), rest());
    println!(
        "LowPriorityStandbyList: {} MB before, {} MB after; the rest {} MB before, {} MB after",
        lowest_before / MB,
        lowest / MB,
        rest_before / MB,
        kept / MB
    );
    if kept < rest_before / 2 {
        return Err("LowPriorityStandbyList: it emptied more than its own list".into());
    }
    if lowest_before < 10 * MB {
        println!("LowPriorityStandbyList: NOT PROVEN, Windows held almost no such pages");
    } else if lowest >= lowest_before / 2 {
        return Err("LowPriorityStandbyList: emptying did not halve the number".into());
    }
    Ok(())
}

/// Its effect cannot be measured well, so the call only has to succeed.
fn registry() -> Result<(), String> {
    let config = PathBuf::from(std::env::var("SystemRoot").unwrap()).join(r"System32\config");
    let written = || {
        ["SYSTEM", "SOFTWARE"].map(|hive| {
            std::fs::metadata(config.join(hive))
                .and_then(|file| file.modified())
                .ok()
        })
    };
    let before = written();
    empty(Area::RegistryCache)?;
    println!(
        "RegistryCache: hives written {before:?} before, {:?} after",
        written()
    );
    Ok(())
}

/// One test, because the areas would disturb each other side by side.
#[test]
#[ignore = "cleans the memory of this machine"]
fn every_area_does_what_it_says() {
    assert_eq!(
        std::env::var("VIRO_DISPOSABLE_MACHINE").as_deref(),
        Ok("1"),
        "refusing to clean the memory of a machine that is not marked as disposable"
    );
    let results = [
        low_priority(),
        prove(
            Area::WorkingSets,
            ENOUGH,
            || Holder::start("hold"),
            Holder::working_set,
        ),
        // Reading a file does not always grow this number, but it is never
        // empty on a running machine, so less is enough.
        prove(Area::SystemFileCache, 10 * MB, TempFile::cached, |_| {
            system_cache()
        }),
        prove(Area::ModifiedFileCache, ENOUGH, TempFile::waiting, |_| {
            dirty_cache()
        }),
        prove(
            Area::ModifiedPageList,
            ENOUGH,
            || Holder::start("give back"),
            |_| modified(),
        ),
        prove(
            Area::StandbyList,
            ENOUGH,
            || TempFile::on_standby(MEMORY_PRIORITY_NORMAL),
            |_| standby(),
        ),
        registry(),
    ];
    let failed: Vec<String> = results.into_iter().filter_map(Result::err).collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
