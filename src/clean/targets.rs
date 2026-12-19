//! Built-in cleanup targets. Add new targets here.

use std::path::PathBuf;

use super::models::{CleanKind, TargetDef};

fn user_home() -> Option<PathBuf> {
    dirs::home_dir()
}

fn local_app_data() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}

fn user_temp() -> Vec<PathBuf> {
    std::env::var_os("TEMP")
        .map(PathBuf::from)
        .into_iter()
        .collect()
}

fn windows_temp() -> Vec<PathBuf> {
    vec![PathBuf::from(r"C:\Windows\Temp")]
}

fn windows_update_cache() -> Vec<PathBuf> {
    vec![PathBuf::from(r"C:\Windows\SoftwareDistribution\Download")]
}

fn delivery_optimization() -> Vec<PathBuf> {
    vec![PathBuf::from(
        r"C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache",
    )]
}

fn d3d_cache() -> Vec<PathBuf> {
    local_app_data().map(|d| vec![d.join("D3DSCache")]).unwrap_or_default()
}

fn thumbnail_cache() -> Vec<PathBuf> {
    local_app_data().map(|d| vec![d.join(r"Microsoft\Windows\Explorer")]).unwrap_or_default()
}

fn crash_dumps() -> Vec<PathBuf> {
    local_app_data().map(|d| vec![d.join("CrashDumps")]).unwrap_or_default()
}

fn error_reports() -> Vec<PathBuf> {
    local_app_data()
        .map(|d| vec![d.join(r"Microsoft\Windows\WER")])
        .unwrap_or_default()
}

fn winget_logs() -> Vec<PathBuf> {
    local_app_data()
        .map(|d| {
            vec![d.join(r"Packages\Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\LocalState\DiagOutputDir")]
        })
        .unwrap_or_default()
}

fn windows_old() -> Vec<PathBuf> {
    user_home().map(|_| vec![PathBuf::from(r"C:\Windows.old")]).unwrap_or_default()
}

pub fn builtin() -> Vec<TargetDef> {
    vec![
        TargetDef {
            id: "user-temp",
            label: "User temp files",
            description: "Leftovers in your %TEMP% folder, including winget installer cache.".into(),
            kind: CleanKind::Temp,
            requires_admin: false,
            roots: user_temp,
        },
        TargetDef {
            id: "windows-temp",
            label: "Windows temp files",
            description: r"System temp folder (C:\Windows\Temp).".into(),
            kind: CleanKind::Temp,
            requires_admin: true,
            roots: windows_temp,
        },
        TargetDef {
            id: "windows-update-cache",
            label: "Windows Update cache",
            description: "Downloaded update packages already installed.".into(),
            kind: CleanKind::Cache,
            requires_admin: true,
            roots: windows_update_cache,
        },
        TargetDef {
            id: "delivery-optimization",
            label: "Delivery Optimization cache",
            description: "P2P update chunks shared with other PCs.".into(),
            kind: CleanKind::Cache,
            requires_admin: true,
            roots: delivery_optimization,
        },
        TargetDef {
            id: "d3d-shader-cache",
            label: "DirectX shader cache",
            description: "Cached GPU shader blobs; rebuilt on demand.".into(),
            kind: CleanKind::Cache,
            requires_admin: false,
            roots: d3d_cache,
        },
        TargetDef {
            id: "thumbnail-cache",
            label: "Thumbnail cache",
            description: "Explorer thumbcache databases; Explorer may lock them.".into(),
            kind: CleanKind::Cache,
            requires_admin: false,
            roots: thumbnail_cache,
        },
        TargetDef {
            id: "crash-dumps",
            label: "Crash dumps",
            description: "Minidumps from crashed apps (%LOCALAPPDATA%\\CrashDumps).".into(),
            kind: CleanKind::CrashDumps,
            requires_admin: false,
            roots: crash_dumps,
        },
        TargetDef {
            id: "error-reports",
            label: "Error reports (WER)",
            description: "Windows Error Reporting queues and archives.".into(),
            kind: CleanKind::Logs,
            requires_admin: false,
            roots: error_reports,
        },
        TargetDef {
            id: "winget-logs",
            label: "Winget logs",
            description: "Package manager diagnostic logs.".into(),
            kind: CleanKind::Logs,
            requires_admin: false,
            roots: winget_logs,
        },
        TargetDef {
            id: "windows-old",
            label: "Windows.old",
            description: "Leftover from a Windows upgrade; huge, but irreversible.".into(),
            kind: CleanKind::Temp,
            requires_admin: true,
            roots: windows_old,
        },
    ]
}
