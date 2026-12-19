// Mirrors of the Rust models in src-tauri/src/**. Keep both sides in sync.
// All serde structs use camelCase on the wire.

export type RetentionMode = "inherit" | "keep-all" | "keep-last" | "delete-all";

export type AppSource = "registry" | "winget";

export interface InstalledApp {
  id: string; // stable id, e.g. the registry uninstall key path
  wingetId: string | null;
  name: string;
  version: string | null;
  publisher: string | null;
  installLocation: string | null;
  uninstallString: string | null;
  source: AppSource;
}

export interface UpdateCandidate {
  appId: string;
  name: string;
  currentVersion: string | null;
  availableVersion: string | null;
  wingetId: string | null;
}

export interface UpdateScan {
  wingetAvailable: boolean;
  updates: UpdateCandidate[];
  note: string | null;
}

export interface UpdateResult {
  appId: string;
  success: boolean;
  message: string;
}

export type CleanKind = "temp" | "cache" | "logs" | "crash-dumps";

export interface CleanEntry {
  path: string;
  sizeBytes: number;
  fileCount: number;
  isDir: boolean;
  modifiedMs: number | null;
}

export interface ScannedTarget {
  id: string;
  label: string;
  description: string;
  kind: CleanKind;
  requiresAdmin: boolean;
  sizeBytes: number;
  fileCount: number;
  truncated: boolean;
  entries: CleanEntry[];
}

export interface CleanReport {
  removedCount: number;
  freedBytes: number;
  failed: { path: string; message: string }[];
}

export type SuggestionReason = "old-installer" | "large-old-file" | "windows-old";

export interface SuggestedFile {
  path: string;
  sizeBytes: number;
  reason: SuggestionReason;
  modifiedMs: number | null;
}

export interface Settings {
  autoCleanAfterUpdate: boolean;
  defaultRetainOldVersions: boolean;
  appPolicies: Record<string, RetentionMode>;
  cleanerExclusions: string[];
}
