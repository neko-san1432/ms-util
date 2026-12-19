use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppSource {
    Registry,
    Winget,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)] // data model; every field is used by milestone 2-3 features
pub struct InstalledApp {
    /// Stable id (registry uninstall key path for now). Used for policies.
    pub id: String,
    pub winget_id: Option<String>,
    pub name: String,
    pub version: Option<String>,
    pub publisher: Option<String>,
    pub install_location: Option<PathBuf>,
    pub uninstall_string: Option<String>,
    pub source: AppSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)] // wired in milestone 2
pub struct UpdateCandidate {
    pub app_id: String,
    pub name: String,
    pub current_version: Option<String>,
    pub available_version: Option<String>,
    pub winget_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)] // wired in milestone 2
pub struct UpdateScan {
    pub winget_available: bool,
    pub updates: Vec<UpdateCandidate>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)] // wired in milestone 2
pub struct UpdateResult {
    pub app_id: String,
    pub success: bool,
    pub message: String,
}
