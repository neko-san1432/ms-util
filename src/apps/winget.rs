//! `winget` integration — the update engine.
//!
//! winget is preinstalled on up-to-date Windows 10/11 ("App Installer").
//! Scaffold status: availability detection is live; listing and running
//! upgrades land in the next milestone.

use std::os::windows::process::CommandExt;

use crate::error::{Error, Result};

pub fn available() -> bool {
    std::process::Command::new("winget")
        .arg("--version")
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

/// TODO(milestone 2): list available upgrades.
///
/// Plan: run `winget upgrade --include-unknown` and parse the table (or the
/// official COM API `IWinPackageManager`) into `UpdateCandidate`s, then match
/// each one back to a registry `InstalledApp` to fill `winget_id`.
#[allow(dead_code)] // milestone 2
pub fn list_upgrades() -> Result<()> {
    Err(Error::NotYetImplemented(
        "winget upgrade listing lands in milestone 2".into(),
    ))
}

/// TODO(milestone 2): run a single upgrade.
///
/// Plan: `winget upgrade --id <winget_id> --silent --accept-package-agreements
/// --accept-source-agreements` with streamed progress events to the UI.
/// Some upgrades trigger UAC on their own; that is expected.
#[allow(dead_code)] // wired to the UI in milestone 2
pub fn run_upgrade(_winget_id: &str) -> Result<()> {
    Err(Error::NotYetImplemented(
        "one-click updates land in milestone 2".into(),
    ))
}

/// TODO(milestone 2): match registry apps to winget package ids
/// (name + publisher heuristics first, cached results afterwards).
#[allow(dead_code)] // milestone 2
pub fn match_winget_ids() -> Result<()> {
    Err(Error::NotYetImplemented(
        "winget id matching lands in milestone 2".into(),
    ))
}
