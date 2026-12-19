//! Deletion of user-approved entries.
//!
//! Scaffold status: permanent deletion only. Recycle-Bin-aware deletion
//! (IFileOperation) is on the roadmap — until then the UI must warn users.

use std::fs;

use super::models::{CleanReport, FailedEntry};
use super::walker::is_excluded;
use crate::error::{Error, Result};

pub fn remove_all(paths: &[String], exclusions: &[String]) -> Result<CleanReport> {
    let mut report = CleanReport {
        removed_count: 0,
        freed_bytes: 0,
        failed: Vec::new(),
    };

    for raw in paths {
        let path = std::path::Path::new(raw);
        if is_excluded(path, exclusions) {
            report.failed.push(FailedEntry {
                path: raw.clone(),
                message: "protected by a cleaner exclusion".into(),
            });
            continue;
        }
        let size = super::walker::stats(path).size_bytes;
        let outcome = if path.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        };
        match outcome {
            Ok(()) => {
                report.removed_count += 1;
                report.freed_bytes += size;
            }
            Err(e) => report.failed.push(FailedEntry {
                path: raw.clone(),
                message: e.to_string(),
            }),
        }
    }

    Ok(report)
}

/// Explicit guard so permanent deletion is always a conscious choice.
#[allow(dead_code)] // wired to the UI when recycle-bin support lands (M4)
pub fn require_permanent_consent(to_recycle_bin: bool) -> Result<()> {
    if to_recycle_bin {
        return Err(Error::NotYetImplemented(
            "recycle-bin deletion lands in a later milestone; use permanent delete for now".into(),
        ));
    }
    Ok(())
}
