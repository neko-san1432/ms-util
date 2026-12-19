pub mod delete;
pub mod models;
pub mod suggest;
pub mod targets;
pub mod walker;

use crate::error::Result;
use crate::clean::models::ScannedTarget;

/// Scan every built-in target and turn it into UI-ready data
/// (top-level entries with recursive sizes, largest first).
pub fn scan_targets(exclusions: &[String]) -> Result<Vec<ScannedTarget>> {
    let mut out = Vec::new();
    for def in targets::builtin() {
        let roots = (def.roots)();
        let (entries, truncated) = walker::top_level_entries(&roots, exclusions);
        out.push(ScannedTarget {
            id: def.id.into(),
            label: def.label.into(),
            description: def.description,
            kind: def.kind,
            requires_admin: def.requires_admin,
            size_bytes: entries.iter().map(|e| e.size_bytes).sum(),
            file_count: entries.iter().map(|e| e.file_count).sum(),
            truncated,
            entries,
        });
    }
    Ok(out)
}
