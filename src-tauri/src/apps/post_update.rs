//! Post-update auto-clean: the piece that removes superseded versions and
//! installers after a successful update, honoring each app's retention policy.
//!
//! Scaffold status: flow is defined, execution lands in milestone 3.

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::settings::Settings;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)] // wired to the update flow in milestone 3
pub struct PostUpdateReport {
    pub app_id: String,
    pub retained: bool,
    pub freed_bytes: u64,
    pub removed: Vec<String>,
}

/// Planned flow after a successful `winget upgrade`:
///
/// 1. Resolve the app's [`crate::settings::RetentionMode`]
///    (`Inherit` → `settings.resolves_to_retain`).
/// 2. If retaining — stop here, nothing is deleted.
/// 3. Otherwise, in order:
///    a. purge superseded installers from the winget cache that belong to
///       this app (`%TEMP%\WinGet\...`),
///    b. run any app-specific cleanup hooks (e.g. installer leftovers in
///       `InstallLocation`),
///    c. when `KeepLast(n)` is set, keep the newest `n` version artifacts
///       and delete the rest.
#[allow(dead_code)] // wired to the update flow in milestone 3
pub fn run(app_id: &str, _settings: &Settings) -> Result<PostUpdateReport> {
    Err(Error::NotYetImplemented(format!(
        "post-update auto-clean for '{app_id}' lands in milestone 3"
    )))
}
