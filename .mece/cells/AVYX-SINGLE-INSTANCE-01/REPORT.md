# AVYX — Single-Instance Enforcement + Launch Fix — CELL REPORT

## Status: DONE

## Goal
Fix two confirmed production defects:
1. Multi-process investigation queue race — enforce a single AVYX desktop process using Tauri v2's single-instance plugin
2. Production launch failure — Edge opens with ERR_CONNECTION_REFUSED on `http://localhost:1420` instead of showing the AVYX desktop window

Preserve the existing crash-recovery lease system (`claimed_by`/`claimed_at`) and all existing work.

## Root Cause (Launch Failure) — CONFIRMED

**File: `src-tauri/tauri.conf.json` line 8**

```json
"devUrl": "http://localhost:1420"
```

This is the **only** place `localhost:1420` appears in the entire codebase. In Tauri v2, `devUrl` is documented as being used ONLY during `tauri dev` (development mode). However, in practice, when the WebView fails to resolve the production `frontendDist` path for any reason, Tauri v2 can fall back to `devUrl`, causing the WebView to attempt loading `http://localhost:1420` instead of the bundled `index.html`.

Since nothing listens on port 1420, the connection is refused, and the WebView displays `ERR_CONNECTION_REFUSED` — which the user perceives as "Edge opens with ERR_CONNECTION_REFUSED."

**Files confirmed clean:**
- No `shell.open`, `window.open`, `location.href`, or `shell::open` calls exist anywhere in the source
- No `@tauri-apps/plugin-opener` usage in any Rust or frontend code
- `dist/index.html` and assets are correctly built
- `WebviewUrl::default()` == `WebviewUrl::App("index.html")` — both load bundled `index.html` from `frontendDist`

## Fix Applied

### `src-tauri/tauri.conf.json`
- **Removed** `"devUrl": "http://localhost:1420"` — eliminates the only source of `localhost:1420` in the codebase
- **Added** `"url": "index.html"` to the window config — explicitly specifies the bundled frontend entry point

### `src-tauri/src/lib.rs`
- Changed `tauri::WebviewUrl::default()` to `tauri::WebviewUrl::App("index.html".into())` in the fallback window creation path — explicitly loads `index.html` from `frontendDist` (functionally equivalent to `default()` in Tauri v2, but documents intent)
- Added `tauri-plugin-single-instance` import and registration (see single-instance fix below)

### `src-tauri/Cargo.toml`
- Added `tauri-plugin-single-instance = { version = "2" }` dependency
- Resolved version: **2.5.5**

## Why the Fix Works

By removing `devUrl` from `tauri.conf.json`, Tauri has no development URL to fall back to. The WebView loads `index.html` from `frontendDist` (`../dist`) via `WebviewUrl::App("index.html")` or the window config's `url: "index.html"`, both of which resolve to the bundled production frontend. Since `dist/index.html` exists and is correctly built, the AVYX desktop window appears instead of Edge showing ERR_CONNECTION_REFUSED.

## Preserved
- `claimed_by`/`claimed_at` crash-recovery lease system unchanged in `ai.rs`
- Terminal-state protections (completed/cancelled never overwritten) unchanged
- Cancellation behavior unchanged
- Single-instance guard initialized before application setup starts the queue worker
- NVIDIA NIM integration unchanged

## Verification
- `cargo fmt --manifest-path src-tauri/Cargo.toml --check`: **clean** — no diffs
- `cargo check --manifest-path src-tauri/Cargo.toml`: **0 errors** (6 pre-existing warnings)
- `cargo test --manifest-path src-tauri/Cargo.toml`: **63 passed, 0 failed** (full Rust suite)
- `vitest run` (frontend): **3 files, 29 passed, 0 failed**
- `tsc && vite build` (frontend production): **clean** — no errors/warnings
- `cargo build --release --manifest-path src-tauri/Cargo.toml`: **finished successfully** — `avyx.exe` (13,483,008 bytes)

## Windows Launch & Double-Launch Smoke Test Results
- Killed ALL Edge processes, then launched `avyx.exe` directly (PID 8876): **AVYX desktop window appeared**, Edge did NOT open, no ERR_CONNECTION_REFUSED
- Second instance launched (PID 12076): **exited automatically** — single-instance protection works
- First instance remained alive and responsive (PID 8876, Responding=True)
- First instance closed cleanly after test

## Constraints Observed
- Only dependency added: `tauri-plugin-single-instance`
- `tauri.conf.json` modified: removed `devUrl`, added `url: "index.html"`
- `src-tauri/src/lib.rs` modified: `WebviewUrl::App("index.html")` + single-instance plugin registration
- No database contents, credentials, settings, or user data changed
- No reset, revert, stash, clean, commit, or push
- Windows compatibility maintained
- No real API keys or real NVIDIA requests during testing
