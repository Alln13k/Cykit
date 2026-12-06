#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod appearance;
mod assistant;
mod backups;
mod catalog;
mod environments;
mod execution;
mod install;
mod jobs;
mod notes;
mod package_adapters;
mod platforms;
mod preferences;
#[cfg(windows)]
mod process_group;
mod rootme;
mod sessions;
mod terminals;
mod timer;
mod toolbox;
mod updates;
mod vault;
mod wsl;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Updates::default())
        .manage(terminals::Terminals::default())
        .manage(install::InstallState::default())
        .manage(rootme::RootMeState::default())
        .manage(jobs::Jobs::default())
        .manage(assistant::AssistantState::default())
        .setup(|app| {
            backups::apply_pending(app.handle()).map_err(std::io::Error::other)?;
            jobs::recover(app.handle()).map_err(std::io::Error::other)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            use tauri::{Emitter, Manager};
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.state::<install::InstallState>().busy() {
                    api.prevent_close();
                    let _ = window.emit("installation-active", ());
                    return;
                }
                if window.state::<terminals::Terminals>().has_terminals() {
                    api.prevent_close();
                    let _ = window.emit("terminal-close-requested", ());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            assistant::assistant_key,
            assistant::assistant_test,
            assistant::assistant_history,
            assistant::assistant_send,
            assistant::assistant_confirm,
            environments::environment_inventory,
            environments::environment_info,
            environments::environment_files,
            environments::environment_path,
            environments::environment_settings,
            toolbox::toolbox_catalog,
            toolbox::toolbox_detect,
            toolbox::toolbox_link,
            toolbox::toolbox_plan,
            toolbox::toolbox_favorites,
            jobs::installation_start,
            jobs::installation_list,
            jobs::installation_input,
            wsl::wsl_plan,
            wsl::wsl_execute,
            terminals::execution_terminal,
            preferences::appearance_save,
            backups::backup_list,
            backups::backup_create,
            backups::backup_automatic,
            backups::backup_restore,
            updates::update_check,
            updates::update_install,
            install::tool_install_plan,
            install::tool_install,
            catalog::tool_catalog,
            catalog::tool_favorite,
            catalog::tool_open,
            rootme::rootme_preview,
            rootme::rootme_import,
            rootme::rootme_key_present,
            rootme::rootme_key_save,
            rootme::rootme_key_delete,
            notes::note_read,
            notes::note_save,
            preferences::preferences_read,
            preferences::preferences_save,
            platforms::open_platform,
            sessions::session_create,
            sessions::session_list,
            sessions::session_save,
            terminals::terminal_create,
            terminals::terminal_write,
            terminals::terminal_read,
            terminals::terminal_resize,
            terminals::terminal_close,
            terminals::terminal_close_all,
            terminals::terminal_layout_load,
            terminals::terminal_layout_save,
            sessions::timer_checkpoint
        ])
        .build(tauri::generate_context!())
        .expect("impossible de démarrer Cykit")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                use tauri::Manager;
                let _ = app.state::<terminals::Terminals>().close_all();
            }
        });
}
