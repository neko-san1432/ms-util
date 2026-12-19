//! Commands for reading and persisting settings.

use tauri::State;

use crate::error::{Error, Result};
use crate::settings::{RetentionMode, Settings};

#[tauri::command]
pub fn get_settings(state: State<'_, crate::AppState>) -> Result<Settings> {
    Ok(state.settings.lock().unwrap().clone())
}

#[tauri::command]
pub fn set_global_settings(
    state: State<'_, crate::AppState>,
    auto_clean_after_update: bool,
    default_retain_old_versions: bool,
) -> Result<Settings> {
    let mut settings = state.settings.lock().unwrap();
    settings.auto_clean_after_update = auto_clean_after_update;
    settings.default_retain_old_versions = default_retain_old_versions;
    settings.save()?;
    Ok(settings.clone())
}

#[tauri::command]
pub fn set_app_policy(
    state: State<'_, crate::AppState>,
    app_id: String,
    mode: String,
    keep_last: Option<u32>,
) -> Result<Settings> {
    let parsed = match mode.as_str() {
        "inherit" => RetentionMode::Inherit,
        "keep-all" => RetentionMode::KeepAll,
        "keep-last" => RetentionMode::KeepLast(keep_last.unwrap_or(1)),
        "delete-all" => RetentionMode::DeleteAll,
        other => return Err(Error::Settings(format!("unknown retention mode: {other}"))),
    };

    let mut settings = state.settings.lock().unwrap();
    settings.set_policy(&app_id, parsed);
    settings.save()?;
    Ok(settings.clone())
}
