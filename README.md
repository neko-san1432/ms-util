# ms-util

A Windows utility app built in **Rust + Tauri 2**: keep what's installed up to date in one click, keep what's no longer needed cleaned up — with per-app control over what gets retained.

> I just vibe coded this, so yeah. Help is a big help with this project.

## The idea

- **Apps & Updates** — scan everything installed, see which apps have newer versions, update with one click. After each update, old versions and superseded installers are cleaned automatically — but *you* decide per app whether to **retain all old versions**, **keep the last N**, or **delete them all**.
- **Cleaner** — temps, caches, crash dumps, update leftovers… with a checkbox on every file so you can retain anything you'd rather keep. Plus *suggested deletions* (old installers and huge stale files) where nothing is removed unless you allow it.

## Status: scaffold

The skeleton is in place and runs. Milestones:

- [x] **Scaffold** — Tauri 2 + Svelte 5 shell, settings persistence, registry scan, cleaner targets + walker, IPC layer
- [ ] **M2: updates** — parse `winget upgrade`, match registry apps to winget ids, one-click update (per app + bulk), streamed progress
- [ ] **M3: post-update auto-clean** — retention-policy engine (`keep-all` / `keep-last N` / `delete-all`), winget-cache purge, app-specific hooks
- [ ] **M4: polish** — Recycle-Bin-aware deletion (IFileOperation), exclusions editor, Recycle Bin insights, elevated (admin) cleanup mode
- [ ] **M5: packaging** — installer (MSI/NSIS), auto-update for ms-util itself

## Stack

| Layer | Tech |
|---|---|
| Core | Rust 2021, Tauri 2 |
| UI | Svelte 5 + Vite + TypeScript |
| Updates | `winget` (Windows Package Manager) |
| App discovery | Windows uninstall registry (HKLM/HKCU, 64-bit + WOW6432Node) |
| Settings | JSON at `%APPDATA%\ms-util\settings.json` |

## Develop

```powershell
npm install
npm run tauri dev    # runs the desktop app with hot reload
npm run tauri build  # produces the installer
```

Prerequisites: [Rust](https://rustup.rs) (MSVC toolchain), Node.js 18+, and winget (preinstalled on Windows 11 / up-to-date Windows 10). Building the installer also needs the WebView2 runtime, which Windows 11 has out of the box.

## Layout

```
src/                    Svelte UI
  pages/                Dashboard, Apps & Updates, Cleaner, Settings
  lib/                  IPC wrappers + shared types (mirror of Rust models)
src-tauri/
  src/apps/             registry scan · winget engine · post-update auto-clean
  src/clean/            cleanup targets · size walker · deletion · suggestions
  src/commands/         Tauri command layer (thin)
  src/settings.rs       global toggles + per-app RetentionMode, persisted as JSON
```

## Notes

- Scaffold behavior: cleaner deletion is **permanent** until M4 adds Recycle-Bin support; the UI warns about this.
- Some targets (Windows Update cache, `C:\Windows\Temp`, `Windows.old`) need admin rights to actually delete — they're flagged with an `admin` badge and will be handled by an elevated mode in M4.
- Some upgrades trigger UAC on their own; that's winget doing its job.
