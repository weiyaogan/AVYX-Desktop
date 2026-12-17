# AVYX-SINGLE-INSTANCE-01 — Enforce Single Desktop Process

## Goal
Fix the confirmed multi-process investigation queue race by enforcing a single AVYX desktop process using Tauri v2's single-instance plugin. Preserve the existing crash-recovery lease system (`claimed_by`/`claimed_at`) and all existing work.

## Constraints
- Tauri v2 single-instance plugin (`tauri-plugin-single-instance`), version compatible with Tauri 2.13.0 / Rust 1.100.0
- Register the plugin FIRST in the builder, before other plugins
- Use `tauri_plugin_single_instance::init(...)`
- On second launch, focus the existing main window; second process exits
- Do not invent config properties/APIs such as `singleInstanceMode` or `app.listenSingleInstance()`
- Preserve `claimed_by`/`claimed_at` crash-recovery lease system
- Single-instance guard initialized before application setup starts the queue worker
- Windows compatibility required
- No reset, revert, stash, clean, commit, or push
- Preserve all existing modifications, debug scripts, untracked files, credentials, database contents, user data
- No real API keys or real NVIDIA requests during testing

## Changes Required
1. `src-tauri/Cargo.toml` — add `tauri-plugin-single-instance` dependency (desktop targets)
2. `src-tauri/src/lib.rs` — register plugin first in `tauri::Builder::default()`, implement single-instance handler that focuses existing main window on second launch
3. `src-tauri/tauri.conf.json` — no changes needed (single-instance is plugin-based in Tauri v2)

## Verification
- `cargo fmt --check` clean
- `cargo check` clean
- Full Rust test suite passes
- Frontend tests pass (`vitest run`)
- Frontend production build passes (`tsc && vite build`)
- Windows release build passes (`cargo tauri build`)
- Launch smoke test: first instance starts and remains responsive
- Double-launch smoke test: second instance exits/focuses first; original process alive; no second queue worker

## Files to Create
- `.mece/cells/AVYX-SINGLE-INSTANCE-01/TASK.md`
- `.mece/cells/AVYX-SINGLE-INSTANCE-01/REPORT.md`

## Files to Update
- `.mece/WAVE.md`
