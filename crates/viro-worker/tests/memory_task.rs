//! Shows that an account without administrator access can clean memory through
//! VIRO's scheduled task, and can do nothing else with it. It makes the task, an
//! account and a folder in Program Files, so it runs only where
//! `VIRO_DISPOSABLE_MACHINE` is set to 1, such as a virtual machine or a CI runner.
//!
//! `cargo test -p viro-worker --test memory_task`
//!
//! The task starts the program that made it. So this program has no test harness
//! and plays every part itself, from its own folder in Program Files.
#![cfg(windows)]

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use viro_core::engine::Engine;
use viro_core::journal::{Journal, Outcome};
use viro_core::memory::{AREAS, Area};
use viro_core::mode::Mode;
use viro_core::own::Own;
use viro_core::plan::{Histories, Intent, plan};
use viro_core::protocol::{Request, Response, receive, send};
use viro_windows::settings::{Windows, own};
use viro_windows::{elevation::is_elevated, facts::facts, pipe::PipeServer};
use viro_worker::{MemoryClient, run_memory};

/// The process that the task starts leaves this next to itself.
const TOKEN: &str = "token.csv";

/// Windows needs no password from a person here, and the account is gone afterwards.
const AS_A_NORMAL_ACCOUNT: &str = r#"
$ErrorActionPreference = 'Stop'
$password = ConvertTo-SecureString "$([guid]::NewGuid())-Aa1" -AsPlainText -Force
$account = New-LocalUser viro-test -Password $password
try {
    Add-LocalGroupMember -SID S-1-5-32-545 -Member $account
    $login = New-Object Management.Automation.PSCredential "$env:COMPUTERNAME\viro-test", $password
    $run = Start-Process .\viro.exe normal-account -Credential $login -WorkingDirectory $pwd -Wait -PassThru `
        -RedirectStandardOutput out.txt -RedirectStandardError problems.txt
    Get-Content out.txt, problems.txt
    exit $run.ExitCode
} finally {
    Remove-LocalUser viro-test
}
"#;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Ok(Mode::Memory { pipe }) = Mode::parse(&args) {
        return clean_for(&pipe);
    }
    match args.first().map(String::as_str) {
        Some("administrator") => administrator(),
        Some("normal-account") => normal_account(),
        Some("other-program") => other_program(),
        _ if std::env::var("VIRO_DISPOSABLE_MACHINE").as_deref() == Ok("1") => install(),
        _ => println!("skipped: this machine is not marked as disposable"),
    }
}

/// VIRO makes the task only for a program that nobody else can replace.
fn install() {
    let folder = PathBuf::from(std::env::var_os("ProgramFiles").unwrap()).join("VIRO memory test");
    std::fs::create_dir_all(&folder).unwrap();
    let program = std::env::current_exe().unwrap();
    for name in ["viro.exe", "other.exe"] {
        std::fs::copy(&program, folder.join(name)).unwrap();
    }
    let result = Command::new(folder.join("viro.exe"))
        .arg("administrator")
        .current_dir(&folder)
        .status();
    let removed = std::fs::remove_dir_all(&folder);
    assert!(result.unwrap().success());
    removed.unwrap();
}

fn administrator() {
    assert!(is_elevated().unwrap());
    let journal = std::env::temp_dir().join(format!("viro-task-{}.jsonl", std::process::id()));
    let mut engine = Engine::open(Windows, Journal::open(&journal).unwrap()).unwrap();
    let mut change = |intent: &Intent| {
        let histories = Histories {
            user: engine.changes(),
            machine: engine.changes(),
        };
        let work = plan(intent, &Windows, &facts(), histories).unwrap().work;
        assert_eq!(engine.run(work), Ok(Outcome::Verified));
    };

    change(&Intent::Own {
        entry: Own::MemoryTask,
        enabled: true,
    });
    assert_eq!(Own::MemoryTask.is_on(&Windows), Ok(true));

    let status = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", AS_A_NORMAL_ACCOUNT])
        // PowerShell 7 leaves its own modules here, which this one cannot load.
        .env_remove("PSModulePath")
        .stdin(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "the normal account: {status}");

    let token = std::fs::read_to_string(TOKEN).unwrap();
    println!("the process of the task:\n{token}");
    assert!(token.contains("S-1-5-18"), "it does not run as SYSTEM");
    let privileges: Vec<_> = token
        .split('"')
        .filter(|text| text.starts_with("Se") && text.ends_with("Privilege"))
        // Every process on Windows has this one.
        .filter(|name| *name != "SeChangeNotifyPrivilege")
        .collect();
    assert_eq!(
        privileges,
        [
            "SeIncreaseQuotaPrivilege",
            "SeProfileSingleProcessPrivilege"
        ]
    );

    change(&Intent::Undo {
        subject: Own::MemoryTask.subject().into(),
    });
    assert_eq!(Own::MemoryTask.is_on(&Windows), Ok(false));
    assert!(MemoryClient::start_task().is_err());
    let _ = std::fs::remove_file(journal);
    println!("the task is gone after an undo");
}

/// What `viro.exe memory` does, with a note about who does it.
fn clean_for(pipe: &str) {
    let who = Command::new("whoami.exe")
        .args(["/user", "/priv", "/fo", "csv", "/nh"])
        .output()
        .unwrap();
    std::fs::write(
        std::env::current_exe().unwrap().with_file_name(TOKEN),
        who.stdout,
    )
    .unwrap();
    run_memory(pipe).unwrap();
}

fn everything() -> Vec<Area> {
    AREAS.iter().map(|info| info.area).collect()
}

fn normal_account() {
    assert!(!is_elevated().unwrap());
    assert_eq!(Own::MemoryTask.is_on(&Windows), Ok(true));

    let emptied = MemoryClient::start_task()
        .and_then(|mut client| client.empty(&everything()))
        .unwrap();
    println!("a normal account cleaned: {emptied:?}");
    assert_eq!(emptied.len(), 7);
    assert!(emptied.iter().all(|one| one.problem.is_none()));

    // It cannot remove the task, put another one in its place or change it.
    assert!(own::write(Own::MemoryTask, false).is_err());
    assert!(own::write(Own::MemoryTask, true).is_err());
    let changed = Command::new("schtasks.exe")
        .args(["/change", "/tn", r"\VIRO Memory", "/tr", "cmd.exe"])
        .stdin(Stdio::null())
        .status()
        .unwrap();
    assert!(!changed.success());
    assert_eq!(Own::MemoryTask.is_on(&Windows), Ok(true));

    let answer = ask_for_something_else();
    println!("asked for something else: {answer:?}");
    assert!(answer.is_err());

    let other = Command::new("other.exe").arg("other-program").status();
    assert!(other.unwrap().success());
}

/// The administrator process of VIRO would answer this one.
fn ask_for_something_else() -> std::io::Result<Response> {
    let server = PipeServer::create().unwrap();
    own::start_memory_task(server.id()).unwrap();
    let mut pipe = server.accept(None, Duration::from_secs(15)).unwrap();
    send(&mut pipe, &Request::Status)?;
    receive(&mut pipe)
}

/// The same code in another file. The task starts, and ends without cleaning.
fn other_program() {
    let answer = MemoryClient::start_task().and_then(|mut client| client.empty(&everything()));
    println!("another program: {answer:?}");
    assert!(answer.is_err());
}
