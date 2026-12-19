import { invoke } from "@tauri-apps/api/core";
import type {
  CleanEntry,
  CleanReport,
  InstalledApp,
  ScannedTarget,
  Settings,
  SuggestedFile,
  UpdateResult,
  UpdateScan,
} from "./types";

// --- apps ---------------------------------------------------------------

export function scanInstalledApps(): Promise<InstalledApp[]> {
  return invoke("scan_installed_apps");
}

export function checkUpdates(): Promise<UpdateScan> {
  return invoke("check_updates");
}

export function updateApp(appId: string): Promise<UpdateResult> {
  return invoke("update_app", { appId });
}

// --- cleaner ------------------------------------------------------------

export function scanCleanTargets(): Promise<ScannedTarget[]> {
  return invoke("scan_clean_targets");
}

export function cleanEntries(paths: string[]): Promise<CleanReport> {
  return invoke("clean_entries", { paths });
}

export function scanSuggestedFiles(): Promise<SuggestedFile[]> {
  return invoke("scan_suggested_files");
}

export function cleanSuggestedFiles(paths: string[]): Promise<CleanReport> {
  return invoke("clean_suggested_files", { paths });
}

// --- settings -----------------------------------------------------------

export function getSettings(): Promise<Settings> {
  return invoke("get_settings");
}

export function setGlobalSettings(
  autoCleanAfterUpdate: boolean,
  defaultRetainOldVersions: boolean,
): Promise<Settings> {
  return invoke("set_global_settings", { autoCleanAfterUpdate, defaultRetainOldVersions });
}

export function setAppPolicy(
  appId: string,
  mode: string,
  keepLast: number | null,
): Promise<Settings> {
  return invoke("set_app_policy", { appId, mode, keepLast });
}

// --- helpers ------------------------------------------------------------

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = -1;
  do {
    value /= 1024;
    unit++;
  } while (value >= 1024 && unit < units.length - 1);
  return `${value.toFixed(value >= 100 ? 0 : 1)} ${units[unit]}`;
}

export function formatDate(ms: number | null): string {
  if (ms === null) return "—";
  return new Date(ms).toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

export type { CleanEntry };
