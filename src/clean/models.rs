use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CleanKind {
    Temp,
    Cache,
    Logs,
    CrashDumps,
}

/// Static definition of a cleanup target (what to scan, not what was found).
#[derive(Debug, Clone)]
pub struct TargetDef {
    pub id: &'static str,
    pub label: &'static str,
    pub description: String,
    pub kind: CleanKind,
    /// Needs elevation to actually delete; scanning may still show sizes.
    pub requires_admin: bool,
    /// Resolved at scan time (env vars, etc.).
    pub roots: fn() -> Vec<std::path::PathBuf>,
}

/// A scanned target with real numbers, ready for the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScannedTarget {
    pub id: String,
    pub label: String,
    pub description: String,
    pub kind: CleanKind,
    pub requires_admin: bool,
    pub size_bytes: u64,
    pub file_count: u64,
    /// `true` when the entry list was capped to keep the payload sane.
    pub truncated: bool,
    /// Top-level items under the target's roots, each with recursive size.
    pub entries: Vec<CleanEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanEntry {
    pub path: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub is_dir: bool,
    pub modified_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanReport {
    pub removed_count: u64,
    pub freed_bytes: u64,
    pub failed: Vec<FailedEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedEntry {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SuggestionReason {
    OldInstaller,
    LargeOldFile,
    WindowsOld,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedFile {
    pub path: String,
    pub size_bytes: u64,
    pub reason: SuggestionReason,
    pub modified_ms: Option<i64>,
}

/// Suggestion thresholds.
pub const INSTALLER_MAX_AGE_DAYS: u64 = 30;
pub const LARGE_FILE_MIN_BYTES: u64 = 200 * 1024 * 1024;
pub const LARGE_FILE_MAX_AGE_DAYS: u64 = 180;
