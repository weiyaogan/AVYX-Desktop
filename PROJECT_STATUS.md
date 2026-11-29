# AVYX — Project Status

Last Updated: November 29, 2026 (Core Implementation Sprint: Stages 2, 3, 4, 5 & 6)

---

## 1. Overview
AVYX is a Windows computer health investigator built using Tauri 2, React 18, TypeScript, and Rust. Its purpose is to detect significant Windows errors from the Windows Event Log, persist them in a local SQLite database, investigate them using AI, explain possible causes, and recommend actionable remediation steps to the user without ever executing automatic repairs.

---

## 2. Status Categorization

To maintain strict engineering transparency, system capabilities are divided into three distinct categories:

### A. Implemented Functionality (Tested and Verified)
- **Windows Event Log Monitoring Engine (Stage 2)**:
  - Rust background thread subscribing to Windows Event Log (`wevtapi.dll` via `windows-sys`).
  - Push-based subscription callbacks with bounded MPSC channel forwarding to prevent blocking the Windows Event Log service.
  - Subscribes to `Application` and `System` channels using XPath filter `*[System[(Level=1 or Level=2 or Level=3)]]`.
  - Establishes end-of-log baseline on first launch (`EvtSubscribeToFutureEvents`) or resumes from persisted bookmarks (`EvtSubscribeStartAfterBookmark`).
  - Event XML parsing via `quick-xml` extracting Provider, EventID, Level, TimeCreated, Computer, and EventData.
  - Emits real-time Tauri events (`avyx://incident_detected`, `avyx://event_ingested`).
- **Local SQLite Persistence Layer (Stage 3)**:
  - SQLite database initialized via bundled `rusqlite` with WAL mode and foreign key constraints enabled.
  - Migration engine applying versioned schema migrations (`schema_migrations`, `event_bookmarks`, `raw_events`, `incidents`, `investigation_queue`, `investigations`).
  - Atomic transactions inserting raw events, updating bookmarks, and grouping Critical (Level 1) / Error (Level 2) events into deduplicated `incidents`.
  - Automatic enqueueing of qualifying Critical and Error incidents into `investigation_queue`.
- **AI Investigation Pipeline (Stage 4)**:
  - Background worker polling `investigation_queue` for pending incidents.
  - Secure API key discovery via environment variables (`AVYX_AI_API_KEY` or `GEMINI_API_KEY`) without hardcoded secrets.
  - Local sensitive data redaction engine scrubbing Windows usernames and IPv4 addresses before transmission.
  - Prompt injection defense framing: event log contents wrapped strictly inside `<event_data_untrusted>` boundaries and treated solely as evidence.
  - Cloud client using `reqwest` calling Gemini 1.5 Flash with structured JSON schema output matching `AI_CONTRACT.md`.
  - Strict validation of response payload; saves structured findings to `investigations` and notifies frontend via `avyx://investigation_completed`.
  - Non-blocking design: if no API key is configured, marks queue state as `pending_key` and awaits user setup without crashing or fabricating mock diagnoses.
- **Tauri IPC & Frontend Integration (Stage 5)**:
  - Implemented typed Tauri commands: `get_overview_state`, `get_incidents`, `get_investigation_report`.
  - Connected React frontend (`App.tsx`) to backend commands via `@tauri-apps/api/core` `invoke` and `@tauri-apps/api/event` `listen`.
  - Real-time reactivity: UI refreshes metrics, event log source chips, and incident lists automatically when backend emits ingestion and incident events.
  - Adheres strictly to zero fake data policy: em dashes (`—`) displayed while awaiting monitoring data; real counts and reports displayed once captured.
- **Application Shell & UI (Stage 1 & 1B)**:
  - Full-window desktop layout filling native Windows WebView2 without outer margins or nested duplicate scrollbars.
  - Standard native Windows title bar controls (minimize, maximize, close).
  - AuraOS-inspired sage-green and forest-green visual identity.
  - Overview, Incidents, and Investigation pages with responsive layouts and empty states.
- **Production Desktop Executable (Stage 6)**:
  - Tauri 2 release build compiled into standalone binary: `src-tauri\target\release\avyx.exe` (verified size ~10.8 MB).

### B. Documented Architecture & Engineering Foundation
- **System Architecture**: Detailed in `ARCHITECTURE.md` (Tauri 2 IPC, Rust background worker, Windows Event Log Crimson API integration, SQLite persistence, and reqwest-based AI client).
- **Database Design**: Detailed in `DATABASE_DESIGN.md` (SQLite schema for bookmarks, normalized events, incidents, investigations, and investigation queue at `%LOCALAPPDATA%\AVYX\data\avyx.db`).
- **AI Schema Contract**: Detailed in `AI_CONTRACT.md` (Strict typed JSON request and response payloads, zero prompt instruction leakage, limitations and uncertainty handling).
- **Security & Privacy Posture**: Detailed in `SECURITY.md` (Prompt injection defense treating event text strictly as untrusted data/evidence, DPAPI API key vault, redaction engine, strict no-auto-repair policy).
- **Test Strategy**: Detailed in `TEST_PLAN.md` (Isolated test log generation, bookmark recovery verification, offline graceful degradation, performance benchmarking targets).

### C. Planned Enhancements (Post-MVP)
- **Settings & Credential UI**:
  - UI modal/tab for entering and updating AI provider API keys.
  - Direct Windows Credential Manager DPAPI storage.
- **Advanced Event Filtering**:
  - User-configurable channel subscriptions (e.g. `Microsoft-Windows-Diagnostics-Performance`).
  - Custom retention window and log pruning preferences.

---

## 3. Milestones Roadmap

| Milestone | Scope | Status |
| :--- | :--- | :--- |
| **Stage 1** | Application Shell & Overview Dashboard UI | **Completed & Verified** |
| **Stage 1B** | Incidents & Investigation UI Pages | **Completed & Verified** |
| **Stage 1C** | Engineering Foundation & Architecture Documentation | **Completed & Refined** |
| **Stage 2** | Windows Event Log Ingestion Engine (`wevtapi.dll`) | **Completed & Implemented** |
| **Stage 3** | Local SQLite Persistence Layer & Deduplication | **Completed & Implemented** |
| **Stage 4** | AI Diagnostic Pipeline & Prompt Defense Engine | **Completed & Implemented** |
| **Stage 5** | Frontend-to-Backend IPC Integration & Real-Time Events | **Completed & Implemented** |
| **Stage 6** | Production Release Build & Desktop Verification | **Completed & Verified** |
