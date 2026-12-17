# AVYX-WINDOWS-INTEGRATION-01 — Cell Report

**Wave:** AVYX Release Readiness Audit 01 (12/14/2026)
**Status:** Investigation complete — no source changes made (read-only audit)
**Cell focus:** Tauri plugin initialization order, single-instance behavior, custom protocol configuration, dev vs prod frontend loading, resource paths, Windows filesystem paths/permissions, Credential Manager boundaries, MSI/NSIS configuration consistency, install/launch/uninstall assumptions, release build reproducibility.

## Files Inspected

| File | Lines | Relevance |
|---|---|---|
| `src-tauri/src/lib.rs` | 1-129 | Tauri app setup, single-instance plugin, window creation, queue worker spawning, database init |
| `src-tauri/tauri.conf.json` | 1-46 | Tauri configuration, devUrl, frontendDist, window URL, bundle config, Wix custom template |
| `src-tauri/Cargo.toml` | 1-46 | Tauri dependency features, custom-protocol feature |
| `src-tauri/resources/avyx.wxs` | 1-235 | Custom WIX installer template (INSTALLDIR fix, production config) |
| `src-tauri/target/release/wix/x64/main.wxs` | 1-235 | Generated WXS from tauri build (contains the same fix) |
| `package.json` | 1-35 | Frontend scripts, dependencies |
| `src-tauri/src/main.rs` | 1-6 | Windows subsystem attribute |

## Findings

### WI-01: `tauri.conf.json` still contains `devUrl` pointing to localhost:1420
**Severity:** P2
**Evidence:** `src-tauri/tauri.conf.json:8`
**Details:**
- `devUrl: "http://localhost:1420"` is still present in `tauri.conf.json` (line 8).
- However, `custom-protocol` feature IS enabled in `Cargo.toml` (line 40-41: `default = ["custom-protocol"]`, `custom-protocol = ["tauri/custom-protocol"]`).
- According to Tauri v2 documentation, `devUrl` is only used in dev mode (`tauri dev`). When `custom-protocol` is enabled (production mode), `devUrl` is ignored and `frontendDist` is used instead.
- The `.mece/WAVE.md` and cell reports `AVYX-SINGLE-INSTANCE-01` and `AVYX-RECOVER-LAUNCH-FIX-01` state that `devUrl` was removed, but it is **still present** in the current `tauri.conf.json`.
- **Impact:** Low. In production mode with `custom-protocol`, `devUrl` is ignored. However, it is misleading and could cause confusion. It should be removed for clarity.
- **Note:** The earlier reports claimed `devUrl` was removed, but it is still present in the current file. This is a discrepancy between documentation and reality.

### WI-02: `custom-protocol` feature is correctly enabled
**Severity:** Informational (no bug)
**Evidence:** `src-tauri/Cargo.toml:39-41`
**Details:**
- `default = ["custom-protocol"]` and `custom-protocol = ["tauri/custom-protocol"]` are correctly configured.
- This ensures `cfg(dev)` is `false` in release builds, so Tauri uses production mode with `frontendDist`.
- **This is correct.**

### WI-03: `window.url` is `"index.html"` (correct for production)
**Severity:** Informational (no bug)
**Evidence:** `src-tauri/tauri.conf.json:20`
**Details:**
- `"url": "index.html"` is set in the window config.
- With `custom-protocol` enabled, this resolves to the bundled `index.html` via `tauri://` protocol.
- **This is correct.**

### WI-04: `lib.rs` correctly uses `WebviewUrl::App("index.html".into())` for fallback
**Severity:** Informational (no bug)
**Evidence:** `src-tauri/src/lib.rs:99-103`
**Details:**
- The fallback window creation uses `WebviewUrl::App("index.html".into())` which correctly loads the bundled frontend via the custom protocol.
- **This is correct.**

### WI-05: Single-instance plugin is correctly registered first
**Severity:** Informational (no bug)
**Evidence:** `src-tauri/src/lib.rs:23-30`
**Details:**
- The `single_instance_init` plugin is registered first (line 23), before any other plugin or worker setup.
- The callback focuses the existing window if a second instance is launched.
- **This is correct behavior.**

### WI-06: Queue worker is started in `setup` handler
**Severity:** Informational (no bug)
**Evidence:** `src-tauri/src/lib.rs:79-89`
**Details:**
- `ai::start_queue_worker` is called in the `setup` handler (line 80-89).
- The worker is spawned with `tauri::async_runtime::spawn`.
- **This is correct.**

### WI-07: MSI custom template `src-tauri/resources/avyx.wxs` exists and contains the fix
**Severity:** Informational (no bug)
**Evidence:** `src-tauri/resources/avyx.wxs` (lines 55-75)
**Details:**
- The custom template `src-tauri/resources/avyx.wxs` exists (11,681 bytes).
- It contains the `INSTALLDIR` fix: `INSTALLDIR` has `Secure="yes"` with no `RegistrySearch`, and `PREVIOUSINSTALLDIR` is used as a fallback.
- The `SetProperty` runs `Before="CostFinalize"` which is correct for directory properties.
- **This is correct.**

### WI-08: `tauri.conf.json` references the custom template
**Severity:** Informational (no bug)
**Evidence:** `src-tauri/tauri.conf.json:37-40`
**Details:**
- `"wix": { "template": "resources/avyx.wxs" }` is present.
- This ensures the custom template is used for MSI builds.
- **This is correct.**

### WI-09: `InstallScope="perMachine"` requires administrator elevation
**Severity:** P2
**Evidence:** `src-tauri/target/release/wix/x64/main.wxs:28`
**Details:**
- `InstallScope="perMachine"` means the MSI installs per-machine (to Program Files) and requires administrator privileges.
- This was confirmed by the failed `cargo run --release` test (error 1925: insufficient privileges).
- **Impact:** Medium. Users must run the installer as administrator. This is expected for per-machine installs but should be documented.

### WI-10: Release build uses `cargo build --release` which is correct
**Severity:** Informational (no bug)
**Evidence:** `src-tauri/Cargo.toml:40-41`
**Details:**
- `default = ["custom-protocol"]` ensures `cfg(dev)` is `false` in release builds.
- The release build correctly uses production mode with `frontendDist`.
- **This is correct.**

### WI-11: `resources/` directory contains custom WXS template
**Severity:** Informational (no bug)
**Evidence:** `src-tauri/resources/avyx.wxs` exists
**Details:**
- The custom WXS template is in `src-tauri/resources/avyx.wxs`.
- Tauri CLI references it via `tauri.conf.json` `bundle.windows.wix.template`.
- **This is correct.**

### WI-12: `icons/` directory referenced in `tauri.conf.json` may not exist
**Severity:** P3
**Evidence:** `src-tauri/tauri.conf.json:30-35`
**Details:**
- The `bundle.icon` array references `icons/32x32.png`, `icons/128x128.png`, `icons/128x128@2x.png`, `icons/icon.icns`, `icons/icon.ico`.
- These files were not found in the `src-tauri` directory during inspection.
- **Impact:** Low. Tauri may use default icons if these are missing, but it could cause build warnings or missing icons in the installer.
- **Note:** The custom WXS template (`avyx.wxs`) references `src-tauri/target/release/resources/icon.ico` which may not exist either.

## Missing Test Coverage

| Area | Status |
|---|---|
| MSI install to custom directory | **NOT TESTED** (manually verified but not automated) |
| MSI uninstall | **NOT TESTED** (manually verified but not automated) |
| Single-instance behavior | **NOT TESTED** (manually verified but not automated) |
| Custom protocol production loading | **NOT TESTED** (manually verified but not automated) |
| Dev vs prod URL resolution | **NOT TESTED** |
| Release build reproducibility | **NOT TESTED** |

## Recommended Fixes (Do Not Implement Yet)

1. **P2:** Remove `devUrl` from `tauri.conf.json` since `custom-protocol` is enabled and `devUrl` is ignored in production. It is misleading and could cause confusion.
2. **P3:** Verify that `icons/` directory exists with required icon files, or remove the `icon` array from `tauri.conf.json` to avoid build warnings.
3. **P3:** Document that MSI installation requires administrator privileges due to `InstallScope="perMachine"`.

## Evidence Commands

```bash
# Verify custom-protocol feature is enabled
cargo build --release --manifest-path src-tauri/Cargo.toml

# Check tauri.conf.json
cat src-tauri/tauri.conf.json

# Check WXS template
cat src-tauri/resources/avyx.wxs

# Check generated WXS
cat src-tauri/target/release/wix/x64/main.wxs | head -75
```
