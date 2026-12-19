mod apps;
mod clean;
mod commands;
mod error;
mod settings;

use std::sync::Mutex;

/// Shared app state handed to every Tauri command.
pub struct AppState {
    pub settings: Mutex<settings::Settings>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let settings = settings::Settings::load().unwrap_or_default();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            settings: Mutex::new(settings),
        })
        .invoke_handler(tauri::generate_handler![
            commands::apps::scan_installed_apps,
            commands::apps::check_updates,
            commands::apps::update_app,
            commands::cleaner::scan_clean_targets,
            commands::cleaner::clean_entries,
            commands::cleaner::scan_suggested_files,
            commands::cleaner::clean_suggested_files,
            commands::settings::get_settings,
            commands::settings::set_global_settings,
            commands::settings::set_app_policy,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ms-util");
}
