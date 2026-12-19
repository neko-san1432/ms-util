//! "Suggested deletions" — files the user probably forgot about.
//!
//! Scaffold status: Downloads-folder rules and the Windows.old check are
//! live; Recycle-Bin insights land later.

use std::fs;
use std::path::{Path, PathBuf};

use super::models::{SuggestedFile, SuggestionReason, INSTALLER_MAX_AGE_DAYS, LARGE_FILE_MAX_AGE_DAYS, LARGE_FILE_MIN_BYTES};
use super::walker::{age_days, modified_ms, stats};

const INSTALLER_EXTS: &[&str] = &["exe", "msi", "msix", "msixbundle", "zip", "7z", "rar", "iso"];

const MAX_SUGGESTIONS: usize = 200;

pub fn scan() -> Vec<SuggestedFile> {
    let mut out = Vec::new();

    if let Some(downloads) = dirs::download_dir().or_else(downloads_fallback) {
        collect_download_suggestions(&downloads, &mut out);
    }

    // A leftover Windows upgrade folder is a massive, easy win.
    let windows_old = PathBuf::from(r"C:\Windows.old");
    if windows_old.exists() {
        let s = stats(&windows_old);
        out.push(SuggestedFile {
            path: windows_old.to_string_lossy().into_owned(),
            size_bytes: s.size_bytes,
            reason: SuggestionReason::WindowsOld,
            modified_ms: modified_ms(&windows_old),
        });
    }

    // TODO(milestone 4): Recycle Bin insights (needs IFileOperation / shell APIs).

    out.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    out.truncate(MAX_SUGGESTIONS);
    out
}

fn collect_download_suggestions(downloads: &Path, out: &mut Vec<SuggestedFile>) {
    let Ok(children) = fs::read_dir(downloads) else {
        return;
    };
    for child in children.flatten() {
        let path = child.path();
        // Only top-level files for now; skip folders.
        if !path.is_file() {
            continue;
        }
        let size = child.metadata().map(|m| m.len()).unwrap_or(0);
        let Some(age) = age_days(&path) else { continue };

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();

        let reason = if INSTALLER_EXTS.contains(&ext.as_str()) && age >= INSTALLER_MAX_AGE_DAYS {
            Some(SuggestionReason::OldInstaller)
        } else if size >= LARGE_FILE_MIN_BYTES && age >= LARGE_FILE_MAX_AGE_DAYS {
            Some(SuggestionReason::LargeOldFile)
        } else {
            None
        };

        if let Some(reason) = reason {
            out.push(SuggestedFile {
                path: path.to_string_lossy().into_owned(),
                size_bytes: size,
                reason,
                modified_ms: modified_ms(&path),
            });
        }
    }
}

fn downloads_fallback() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join("Downloads"))
}
