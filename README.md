# AVYX — Windows Computer Health & Incident Investigator

AVYX is a native Windows desktop application built with **Tauri v2**, **Rust**, and **React** that monitors Windows Event Logs (Application and System channels), captures anomalies, groups related events into incidents, and provides clear, actionable AI investigations for troubleshooting system health.

---

## Key Capabilities

- **Real-Time Windows Event Log Ingestion**: Subscribes directly to Windows Event Log channels (`Application` and `System`) using high-performance Windows Event Log APIs (`evntrace` / `wevtapi`).
- **Bookmark & Deduplication Engine**: Persists channel bookmarks and event record IDs in local SQLite to guarantee zero event loss and zero duplicate incident reports across restarts.
- **Automated Incident Correlation**: Groups raw event occurrences into cohesive incident entities with severity classification and original timestamps.
- **AI-Powered Diagnostics**: Formulates structured, human-readable root-cause analyses, possible causes with confidence likelihoods, supporting evidence, and actionable manual remediation steps.
- **Benign Event Disambiguation**: Distinguishes normal Windows platform fallback patterns (such as standard DCOM Event ID 10016 warnings) from genuine functional failures, preventing unnecessary registry modifications.
- **Clear Synthetic Event Labeling**: Ingestion validation test events (`AVYX-Test-Source`) are clearly identified as synthetic tests with no repairs recommended.

---

## Windows Requirements

- **Operating System**: Windows 10 (version 1809 or higher) or Windows 11 (64-bit x64).
- **Runtime Component**: Microsoft Edge WebView2 Runtime (pre-installed on modern Windows 10 and all Windows 11 systems).
- **Network**: Internet connection required only for formulating AI investigation reports via NVIDIA API. Core event log monitoring and local SQLite persistence function completely offline.

---

## Installation Instructions

Download the latest release package from the [Releases](https://github.com/aemkay/AVYX/releases) section:

### Option 1: Standard Setup (NSIS Installer) — Recommended
1. Download `avyx_0.1.0_x64-setup.exe`.
2. Double-click to run the installer.
3. Follow the installation wizard. AVYX will be installed and added to your Start Menu.

### Option 2: Enterprise / System Installer (MSI)
1. Download `avyx_0.1.0_x64_en-US.msi`.
2. Double-click or run via administrative PowerShell:
   ```powershell
   msiexec /i avyx_0.1.0_x64_en-US.msi
   ```

---

## AI API Key Configuration

To enable automated AI diagnostic assessments, configure your NVIDIA API key:

### Setting via Windows Credential Manager (Recommended — Persistent)

1. Open AVYX and navigate to **Settings**.
2. Enter your **NVIDIA API Key** (keys start with `nvapi-`) in the **NVIDIA NIM AI Provider** section.
3. Click **Save API Key**. The key is stored securely in Windows Credential Manager.
4. The investigation queue worker will automatically detect the key and begin processing pending incident investigations.

### Setting via Environment Variable (Alternative)

You may set the `NVIDIA_API_KEY` environment variable:

```powershell
[System.Environment]::SetEnvironmentVariable('NVIDIA_API_KEY', 'nvapi-your_key_here', 'User')
```

3. Restart AVYX. The investigation queue worker will automatically detect the key and begin processing pending incident investigations.

*Note: If no API key is set, event monitoring, incident capture, and all UI views continue to function normally, displaying "API Key Required" on the Investigation view.*

---

## Privacy & Local Data Storage

- **100% Local Incident Storage**: All captured events, incidents, and generated investigation reports are stored locally in an SQLite database located at:
  ```text
  %LOCALAPPDATA%\AVYX\data\avyx.db
  ```
- **Passive Evidence Sanitization**: Before any incident details are sent to the AI investigation API, the evidence is sanitized to strip control characters and null bytes. Personal credentials, file paths, and environment secrets are never ingested or transmitted.
- **Zero Automatic Modification**: AVYX operates strictly as an advisory system. It **never** alters registry keys, never modifies system permissions, and never executes commands automatically. All suggested actions are manual instructions for the administrator.

---

## Known Limitations

- **Windows Only**: Designed specifically for the Windows Event Log infrastructure and Windows APIs; Linux and macOS are not supported.
- **Admin Rights for System Event Ingestion**: Monitoring certain privileged system security events or restricted event logs may require running AVYX with administrative permissions.
- **Model Fallback**: AI investigations default to `nvidia/nemotron-3.5-lightning-30b-a3b` with automatic fallback to `nvidia/nemotron-3-ultra-550b-a55b` if model rate limits are encountered.
