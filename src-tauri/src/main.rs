// Prevents an extra console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

use viro_core::mode::Mode;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();

    // The mode is settled before Tauri starts, so elevated modes never load a
    // web view.
    let outcome = match Mode::parse(&arguments) {
        Ok(Mode::Interface) => viro_lib::run(false).map_err(|error| error.to_string()),
        Ok(Mode::Startup) => viro_lib::run(true).map_err(|error| error.to_string()),
        Ok(Mode::Worker { pipe }) => viro_worker::run(&pipe).map_err(|error| error.to_string()),
        Ok(Mode::Memory { pipe }) => {
            viro_worker::run_memory(&pipe).map_err(|error| error.to_string())
        }
        Ok(Mode::RestoreAll) => {
            viro_windows::console::attach_to_parent();
            viro_lib::restore_all().map_err(|error| error.to_string())
        }
        Ok(Mode::RestoreOwn) => {
            viro_windows::settings::own::remove().map_err(|error| error.to_string())
        }
        Err(error) => {
            viro_windows::console::attach_to_parent();
            Err(error.to_string())
        }
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("VIRO: {message}");
            ExitCode::FAILURE
        }
    }
}
