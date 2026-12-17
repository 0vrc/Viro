fn main() {
    // Listing the commands makes Tauri refuse any that a capability does not
    // grant. Without this list, every command is callable from every window.
    let commands = tauri_build::AppManifest::new().commands(&["app_info", "start_worker"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
        .expect("the Tauri build step failed");
}
