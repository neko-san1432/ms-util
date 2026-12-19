//! Commands for the "Cleaner" page.

use tauri::State;

use crate::clean::{delete, models::*, suggest, targets, walker};
use crate::error::Result;

#[tauri::command(async)]
pub fn scan_clean_targets(state: State<'_, crate::AppState>) -> Result<Vec<ScannedTarget>> {
    let exclusions = state
        .settings
        .lock()
        .map(|s| s.cleaner_exclusions.clone())
        .unwrap_or_default();

    let mut out = Vec::new();
    for def in targets::builtin() {
        let roots = (def.roots)();
        let (entries, truncated) = walker::top_level_entries(&roots, &exclusions);
        let size_bytes = entries.iter().map(|e| e.size_bytes).sum();
        let file_count = entries.iter().map(|e| e.file_count).sum();
        out.push(ScannedTarget {
            id: def.id.into(),
            label: def.label.into(),
            description: def.description,
            kind: def.kind,
            requires_admin: def.requires_admin,
            size_bytes,
            file_count,
            truncated,
            entries,
        });
    }
    Ok(out)
}

#[tauri::command(async)]
pub fn clean_entries(
    state: State<'_, crate::AppState>,
    paths: Vec<String>,
) -> Result<CleanReport> {
    let exclusions = state
        .settings
        .lock()
        .map(|s| s.cleaner_exclusions.clone())
        .unwrap_or_default();
    delete::remove_all(&paths, &exclusions)
}

#[tauri::command(async)]
pub fn scan_suggested_files() -> Result<Vec<SuggestedFile>> {
    Ok(suggest::scan())
}

#[tauri::command(async)]
pub fn clean_suggested_files(
    state: State<'_, crate::AppState>,
    paths: Vec<String>,
) -> Result<CleanReport> {
    let exclusions = state
        .settings
        .lock()
        .map(|s| s.cleaner_exclusions.clone())
        .unwrap_or_default();
    delete::remove_all(&paths, &exclusions)
}
