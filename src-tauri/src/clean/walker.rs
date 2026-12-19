//! Directory walking and size accounting for cleanup targets.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::models::CleanEntry;

/// Cap on listed entries per target so a packed temp folder can't produce
/// a multi-megabyte IPC payload.
const MAX_ENTRIES: usize = 1000;

pub struct DirStats {
    pub size_bytes: u64,
    pub file_count: u64,
}

/// Recursively compute the size and file count of a path.
pub fn stats(path: &Path) -> DirStats {
    let mut stats = DirStats { size_bytes: 0, file_count: 0 };
    accumulate(path, &mut stats, 0);
    stats
}

fn accumulate(path: &Path, stats: &mut DirStats, depth: u8) {
    // Guard against symlink loops and absurd nesting.
    if depth > 40 {
        return;
    }
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    if meta.is_dir() {
        if let Ok(children) = fs::read_dir(path) {
            for child in children.flatten() {
                accumulate(&child.path(), stats, depth + 1);
            }
        }
    } else {
        stats.size_bytes += meta.len();
        stats.file_count += 1;
    }
}

/// Top-level entries under a root, largest first, with recursive sizes.
pub fn top_level_entries(roots: &[PathBuf], exclusions: &[String]) -> (Vec<CleanEntry>, bool) {
    let mut entries = Vec::new();
    let mut truncated = false;

    for root in roots {
        let Ok(children) = fs::read_dir(root) else {
            continue; // missing or unreadable root — skip silently
        };
        for child in children.flatten() {
            if truncated {
                return (entries, true);
            }
            let path = child.path();
            if is_excluded(&path, exclusions) {
                continue;
            }
            let is_dir = child.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let s = stats(&path);
            entries.push(CleanEntry {
                path: path.to_string_lossy().into_owned(),
                size_bytes: s.size_bytes,
                file_count: s.file_count,
                is_dir,
                modified_ms: modified_ms(&path),
            });
            if entries.len() >= MAX_ENTRIES {
                truncated = true;
            }
        }
    }

    entries.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    (entries, truncated)
}

pub fn modified_ms(path: &Path) -> Option<i64> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    modified
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
}

/// A path is excluded when any exclusion fragment is a substring of it.
pub fn is_excluded(path: &Path, exclusions: &[String]) -> bool {
    let as_string = path.to_string_lossy().to_lowercase();
    exclusions
        .iter()
        .any(|frag| as_string.contains(&frag.to_lowercase()))
}

/// Modified age in days (floor), if the file has a valid timestamp.
pub fn age_days(path: &Path) -> Option<u64> {
    let modified = fs::metadata(path).ok()?.modified().ok()?;
    SystemTime::now().duration_since(modified).ok().map(|d| d.as_secs() / 86_400)
}
