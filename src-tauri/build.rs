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
        "get_machine",
        "get_usage",
        "open_page",
        "open_windows_tool",
        "get_maintenance",
        "run_tool",
        "scan_places",
        "clean_places",
        "get_apps",
        "remove_app",
        "open_store_page",
        "get_startup",
        "get_games",
        "pick_program",
        "export_profile",
        "import_profile",
        "record_frames",
        "get_memory_now",
        "get_memory",
        "clean_memory",
        "allow_memory",
        "set_memory_settings",
        "hold_window",
        "get_own_entries",
        "set_window_look",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
        .expect("the Tauri build step failed");
}
