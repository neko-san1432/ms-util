# ms-util

A Windows utility app written in **100% Rust** (egui GUI): keep what's installed up to date in one click, keep what's no longer needed cleaned up — with per-app control over what gets retained.

> I just vibe coded this, so yeah. Help is a big help with this project

## The idea

- **Apps & Updates** — scan everything installed, see which apps have newer versions, update with one click. After each update, old versions and superseded installers are cleaned automatically — but *you* decide per app whether to **retain all old versions**, **keep the last N**, or **delete them all**.
- **Cleaner** — temps, caches, crash dumps, update leftovers… with a checkbox on every file so you can retain anything you'd rather keep. Plus *suggested deletions* (old installers and huge stale files) where nothing is removed unless you allow it.

## Status: scaffold

The skeleton is in place and runs. Milestones:

- [x] **Scaffold** — egui shell, settings persistence, registry scan, cleaner targets + walker, background jobs so the UI never freezes
- [ ] **M2: updates** — parse `winget upgrade`, match registry apps to winget ids, one-click update (per app + bulk), streamed progress
- [ ] **M3: post-update auto-clean** — retention-policy engine (`keep-all` / `keep-last N` / `delete-all`), winget-cache purge, app-specific hooks
- [ ] **M4: polish** — Recycle-Bin-aware deletion, exclusions editor, Recycle Bin insights, elevated (admin) cleanup mode
- [ ] **M5: packaging** — installer, auto-update for ms-util itself

## Stack

| Layer | Tech |
|---|---|
| GUI | egui / eframe (pure Rust, no web tech) |
| Updates | `winget` (Windows Package Manager) |
| App discovery | Windows uninstall registry (HKLM/HKCU, 64-bit + WOW6432Node) |
| Settings | JSON at `%APPDATA%\ms-util\settings.json` |

No Node, no npm, no WebView — `cargo build` produces a single native exe.

## Build

```powershell
cargo run                # dev build, opens the app
cargo build --release    # optimized exe at target\release\ms-util.exe
```

Prerequisites: [Rust](https://rustup.rs) with the MSVC toolchain. That's it.

## Layout

```
src/
  main.rs             app entry + navigation shell (egui)
  ui/                 pages: dashboard, apps & updates, cleaner, settings
  apps/               registry scan · winget engine · post-update auto-clean
  clean/              cleanup targets · size walker · deletion · suggestions
  settings.rs         global toggles + per-app RetentionMode, persisted as JSON
assets/icon.ico       embedded into the exe by build.rs
```

## Notes

- Scaffold behavior: cleaner deletion is **permanent** until M4 adds Recycle-Bin support; the UI warns about this.
- Some targets (Windows Update cache, `C:\Windows\Temp`, `Windows.old`) need admin rights to actually delete — they're flagged with an `admin` badge and will be handled by an elevated mode in M4.
- Some upgrades trigger UAC on their own; that's winget doing its job.
