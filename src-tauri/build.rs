fn main() {
    let permissions = tauri_build::AppManifest::new().commands(&[
        "tool_install_plan",
        "tool_install",
        "tool_catalog",
        "tool_favorite",
        "tool_open",
        "rootme_preview",
        "rootme_import",
        "rootme_key_present",
        "rootme_key_save",
        "rootme_key_delete",
        "note_read",
        "note_save",
        "preferences_read",
        "preferences_save",
        "open_platform",
        "session_create",
        "session_list",
        "session_save",
        "timer_checkpoint",
        "terminal_create",
        "terminal_write",
        "terminal_read",
        "terminal_resize",
        "terminal_close",
        "terminal_close_all",
        "terminal_layout_load",
        "terminal_layout_save",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(permissions))
        .expect("impossible de configurer les permissions Cykit");
}
