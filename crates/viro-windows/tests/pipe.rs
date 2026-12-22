//! The pipe admits only elevated processes, so each test asserts the outcome
//! that fits how it was started. Run the suite both ways to cover everything.

use std::io::{Read, Write};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use viro_core::error::ViroError;
use viro_windows::{elevation::is_elevated, pipe, pipe::PipeServer, process::Process};

const ACCESS_DENIED: i32 = 0x8007_0005_u32 as i32;
const TIMEOUT: Duration = Duration::from_secs(5);

fn this_process() -> Process {
    Process::open(std::process::id()).unwrap()
}

#[test]
fn carries_data_both_ways_when_elevated_and_refuses_otherwise() {
    let server = PipeServer::create().unwrap();
    let id = server.id().to_owned();

    if !is_elevated().unwrap() {
        let error = pipe::connect(&id).unwrap_err();
        assert!(
            matches!(error, ViroError::Windows { code, .. } if code == ACCESS_DENIED),
            "{error}"
        );
        return;
    }

    let client = thread::spawn(move || {
        let mut pipe = pipe::connect(&id).unwrap();
        let mut question = [0; 4];
        pipe.read_exact(&mut question).unwrap();
        pipe.write_all(b"pong").unwrap();
        question
    });
    // As for a scheduled task, whose process Windows does not name.
    let mut pipe = server.accept(None, TIMEOUT).unwrap();
    pipe.write_all(b"ping").unwrap();
    let mut answer = [0; 4];
    pipe.read_exact(&mut answer).unwrap();
    assert_eq!(&answer, b"pong");
    assert_eq!(&client.join().unwrap(), b"ping");
}

#[test]
fn refuses_a_process_it_did_not_start() {
    if !is_elevated().unwrap() {
        return;
    }
    let mut other = Command::new(r"C:\Windows\System32\ping.exe")
        .args(["-n", "30", "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let expected = Process::open(other.id()).unwrap();
    let server = PipeServer::create().unwrap();
    let id = server.id().to_owned();
    let impostor = thread::spawn(move || pipe::connect(&id));

    let error = server.accept(Some(&expected), TIMEOUT).unwrap_err();
    other.kill().unwrap();
    other.wait().unwrap();
    let _ = impostor.join().unwrap();
    assert_eq!(
        error,
        ViroError::WorkerUnavailable {
            reason: "another process tried to take its place".into()
        }
    );
}

#[test]
fn gives_up_when_nothing_connects() {
    let started = Instant::now();
    let error = PipeServer::create()
        .unwrap()
        .accept(Some(&this_process()), Duration::from_millis(200))
        .unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(
        error,
        ViroError::WorkerUnavailable {
            reason: "it did not connect in time".into()
        }
    );
}
