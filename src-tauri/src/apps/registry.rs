//! Installed-app discovery from the Windows uninstall registry.
//!
//! Scans HKLM (64-bit + WOW6432Node) and HKCU uninstall keys — the same
//! places "Apps & Features" reads from.

use std::path::PathBuf;

use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

use super::models::{AppSource, InstalledApp};
use crate::error::Result;

const UNINSTALL_SUBKEYS: &[&str] = &[
    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
];

pub fn scan() -> Result<Vec<InstalledApp>> {
    let mut apps: Vec<InstalledApp> = Vec::new();

    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        let predef = RegKey::predef(hive);
        for subkey in UNINSTALL_SUBKEYS {
            let Ok(uninstall) = predef.open_subkey_with_flags(subkey, KEY_READ) else {
                continue;
            };
            for key_name in uninstall.enum_keys().flatten() {
                let Ok(app_key) = uninstall.open_subkey(&key_name) else {
                    continue;
                };
                let name: Option<String> = app_key.get_value("DisplayName").ok();
                // Entries without a display name are hidden OS components.
                let Some(name) = name else { continue };
                if name.trim().is_empty() {
                    continue;
                }
                // Hide hotfixes and entries marked as system components.
                let system_component: u32 = app_key.get_value("SystemComponent").unwrap_or(0);
                if system_component == 1 || name.starts_with("KB") {
                    continue;
                }

                apps.push(InstalledApp {
                    id: format!("{hive:?}\\{subkey}\\{key_name}"),
                    winget_id: None, // matched against winget in a later milestone
                    name: name.clone(),
                    version: app_key.get_value("DisplayVersion").ok(),
                    publisher: app_key.get_value("Publisher").ok(),
                    install_location: app_key
                        .get_value::<String, _>("InstallLocation")
                        .ok()
                        .filter(|p| !p.trim().is_empty())
                        .map(PathBuf::from),
                    uninstall_string: app_key.get_value("UninstallString").ok(),
                    source: AppSource::Registry,
                });
            }
        }
    }

    // The same app can appear in more than one hive/view; keep one entry.
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name) && a.version == b.version);

    Ok(apps)
}
