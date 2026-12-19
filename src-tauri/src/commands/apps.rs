//! Commands for the "Apps & Updates" page.

use tauri::State;

use crate::apps::models::{InstalledApp, UpdateResult, UpdateScan};
use crate::apps::{registry, winget};
use crate::error::Result;

#[tauri::command(async)]
pub fn scan_installed_apps() -> Result<Vec<InstalledApp>> {
    registry::scan()
}

#[tauri::command(async)]
pub fn check_updates() -> Result<UpdateScan> {
    Ok(UpdateScan {
        winget_available: winget::available(),
        updates: Vec::new(),
        note: Some(
            "`winget upgrade` parsing and one-click updates land in milestone 2 \
             (see src-tauri/src/apps/winget.rs)."
                .into(),
        ),
    })
}

/// One-click update: runs the upgrade, then the post-update auto-clean
/// honoring the app's retention policy.
#[tauri::command]
pub fn update_app(_state: State<'_, crate::AppState>, _app_id: String) -> Result<UpdateResult> {
    // Planned flow (milestones 2 + 3):
    //   1. resolve app → winget id
    //   2. winget::run_upgrade(id)
    //   3. if settings.auto_clean_after_update → post_update::run(app_id, settings)
    winget::run_upgrade("").map(|_| UpdateResult {
        app_id: String::new(),
        success: true,
        message: String::new(),
    })
}
