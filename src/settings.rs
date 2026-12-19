//! Persisted settings: global toggles plus per-app retention policies.
//!
//! Stored as JSON at `%APPDATA%\ms-util\settings.json`.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// How old versions of a specific app are treated after a successful update.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RetentionMode {
    /// Fall back to the global `default_retain_old_versions` flag.
    Inherit,
    /// Keep every old version / installer this app produces.
    KeepAll,
    /// Keep the newest N old versions, delete the rest.
    KeepLast(u32),
    /// Always delete old versions after a successful update.
    DeleteAll,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Run the post-update cleaner automatically after a successful update.
    pub auto_clean_after_update: bool,
    /// Global fallback for apps whose policy is `Inherit`.
    pub default_retain_old_versions: bool,
    /// Per-app retention overrides, keyed by the app's stable id.
    pub app_policies: HashMap<String, RetentionMode>,
    /// Path fragments the cleaner must never touch.
    pub cleaner_exclusions: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_clean_after_update: true,
            default_retain_old_versions: false,
            app_policies: HashMap::new(),
            cleaner_exclusions: Vec::new(),
        }
    }
}

impl Settings {
    pub fn path() -> Result<PathBuf> {
        Ok(dirs::config_dir()
            .ok_or_else(|| Error::Settings("could not resolve %APPDATA%".into()))?
            .join("ms-util")
            .join("settings.json"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(&path)?;
        // A corrupt settings file must never brick the app.
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, serde_json::to_vec_pretty(self)?)?;
        Ok(())
    }

    pub fn policy_for(&self, app_id: &str) -> RetentionMode {
        self.app_policies
            .get(app_id)
            .copied()
            .unwrap_or(RetentionMode::Inherit)
    }

    /// Effective answer to "should old versions of this app be retained?".
    #[allow(dead_code)] // called by the post-update flow in milestone 3
    pub fn resolves_to_retain(&self, app_id: &str) -> bool {
        match self.policy_for(app_id) {
            RetentionMode::Inherit => self.default_retain_old_versions,
            RetentionMode::KeepAll | RetentionMode::KeepLast(_) => true,
            RetentionMode::DeleteAll => false,
        }
    }

    pub fn set_policy(&mut self, app_id: &str, mode: RetentionMode) {
        // `Inherit` simply removes the override.
        if mode == RetentionMode::Inherit {
            self.app_policies.remove(app_id);
        } else {
            self.app_policies.insert(app_id.to_string(), mode);
        }
    }
}
