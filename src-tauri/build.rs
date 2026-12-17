fn main() {
    // Listing the commands makes Tauri refuse any that a capability does not
    // grant. Without this list, every command is callable from every window.
    let commands = tauri_build::AppManifest::new().commands(&[
        "app_info",
        "open_source",
        "get_catalog",
        "get_states",
        "review_changes",
        "apply_changes",
        "get_history",
        "create_restore_point",
        "repair_changes",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
        .expect("the Tauri build step failed");
}
