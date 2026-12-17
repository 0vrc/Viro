//! Prints startup programs, games, removable apps and what cleanup would find.
//! Changes nothing.

use viro_core::jobs::Place;
use viro_windows::settings::Windows;
use viro_windows::{apps, cleanup::Cleaner, startup};

fn main() {
    for entry in startup::entries(&Windows, |_| false).unwrap() {
        println!("{:<5} {:<60} {}", entry.enabled, entry.subject, entry.title);
    }
    println!("{:#?}", startup::known_games());
    for app in apps::installed().unwrap() {
        println!("{:<30} {}", app.app.title, app.version);
    }
    let places = [
        Place::UserTemp,
        Place::ShaderCaches,
        Place::BrowserCaches,
        Place::CrashReports,
        Place::WindowsTemp,
        Place::SystemCrashReports,
        Place::UpdateDownloads,
    ];
    for found in Cleaner::default().scan(&places).unwrap() {
        println!(
            "{:?} files={} MB={} folders={} {:?} {:?}",
            found.place,
            found.files,
            found.bytes >> 20,
            found.folders.len(),
            found.notes,
            found.largest.first()
        );
    }
}
