# AVYX — System Architecture

---

## 1. High-Level Architecture Overview

AVYX is architected as a Windows-native desktop application utilizing Tauri 2. The presentation layer runs within a Windows WebView2 environment powered by React 18, TypeScript, and Vite. The core application logic, Windows Event Log monitoring, SQLite persistence, and AI communication reside entirely within the native Rust backend.

```mermaid
flowchart TD
    subgraph UI ["Frontend (React 18 + TypeScript + Vite)"]
        OV[Overview Page]
        INC[Incidents Page]
        INV[Investigation Page]
        SB[Sidebar Navigation]
        STATE[Local React State / Hooks]
    end

    subgraph IPC ["Tauri 2 IPC Boundary"]
        CMD[Tauri Commands - Invocation]
        EVT[Tauri Events - Asynchronous Stream]
    end

    subgraph RustCore ["Rust Core (src-tauri)"]
        subgraph Ingestion ["Event Ingestion Engine"]
            SUB["EvtSubscribe Push Callback"]
            CHAN["Bounded MPSC Channel"]
            WORKER["Background Ingestion Worker"]
        end
        BOOK["Bookmark & Cursor Engine"]
        DB["SQLite Storage Engine (rusqlite)"]
        QUEUE["Investigation Queue Processor"]
        AI["AI Client (reqwest)"]
        SEC["Credential Manager (DPAPI / Keyring)"]
    end

    subgraph OS ["Windows OS & External Services"]
        EVTLOG[("Windows Application & System Logs")]
        SQLITEDB[("%LOCALAPPDATA%/AVYX/data/avyx.db")]
        WINVAULT["Windows Credential Locker"]
        GEMINI["Cloud AI API Endpoint"]
    end

    UI <-->|invoke / listen| IPC
    IPC <--> RustCore

    EVTLOG -->|EvtSubscribe Push| SUB
    SUB -->|Raw EvtHandle| CHAN
    CHAN -->|Handle Batch| WORKER
    WORKER -->|1. Persist Event| DB
    WORKER -->|2. Update Bookmark| BOOK
    BOOK -->|Persist Bookmark XML| DB
    WORKER -->|Filter: Critical/Error| QUEUE

    QUEUE -->|Sanitized Payload| AI
    AI -->|HTTPS POST| GEMINI
    AI -->|Strict JSON Result| DB
    DB <-->|Read / Write| SQLITEDB
    SEC <-->|Safe Storage| WINVAULT
```

---

## 2. Event Log Architecture: Push Subscriptions vs Pull Subscriptions

### Analysis of Approaches
1. **Pull Subscription (`EvtQuery` + `EvtNext`)**:
   - Requires continuous polling or timer intervals.
   - Wastes CPU cycles when logs are quiet and introduces latency between event occurrence and detection.
   - Requires managing query pagination manually.
2. **Push Subscription (`EvtSubscribe` with Callbacks)**:
   - Registers a native Windows callback via `wevtapi.dll` that triggers immediately when the operating system writes an event to the targeted channel (`Application` or `System`).
   - Highly efficient; zero CPU overhead while idle.

### Recommended Implementation Approach
**AVYX adopts Push Subscriptions using `EvtSubscribe` with asynchronous background offloading.**

To prevent deadlocks and ensure system stability:
- **Lightweight Callback**: The callback function registered with Windows does *no* parsing, I/O, database writes, or formatting. It simply passes the event handle into a bounded Rust asynchronous channel (`crossbeam-channel` or `tokio::sync::mpsc`).
- **Dedicated Background Worker**: An independent background worker thread dequeues event handles, renders the event XML via `EvtRender`, extracts normalized fields, and executes the database transactions.

---

## 3. Event Ingestion Rules & Transaction Safety

1. **Current-End-of-Log Baseline on First Launch**:
   - On initial application startup, AVYX registers the subscription with flag `EvtSubscribeToFutureEvents`.
   - **AVYX does not scan historical logs by default.** It creates an initial baseline bookmark representing the live head of the log, preventing startup lag, disk thrashing, and high memory spikes from years of historical system records.
2. **Strict Transaction Ordering (Persist Event Before Bookmark)**:
   - To guarantee zero data loss across unexpected process crashes or power interruptions, the ingestion pipeline enforces strict write ordering:
     $$\text{Step 1: Write raw event to SQLite} \longrightarrow \text{Step 2: Advance and persist bookmark XML}$$
   - If the application crashes during Step 1, no state is corrupted. Upon relaunch, the existing bookmark resumes, safely retrying the record (guaranteed idempotent by SQLite unique constraints).
3. **Investigation Qualification Criteria**:
   - **Critical** (`Level = 1`) and **Error** (`Level = 2`) events automatically qualify for AI investigation and are enqueued into the investigation queue.
   - **Warning** (`Level = 3`) events are recorded into local storage for contextual evidence and timeline review, but **never** trigger automatic cloud AI investigations.

---

## 4. Frontend & Backend Separation

- **Frontend (WebView2 / React 18)**:
  - Responsible strictly for data presentation, search filtering, and user interactions.
  - Does not communicate directly with the Windows OS or external networks.
  - Subscribes to Tauri events (`avyx://incident-detected`, `avyx://investigation-updated`) to reflect live health changes.
- **Tauri 2 IPC**:
  - Exposes strongly typed command endpoints (`get_monitoring_status`, `list_incidents`, `get_investigation`, `trigger_manual_investigation`).
- **Rust Desktop Core**:
  - Manages all system threads, memory, Windows API interactions, local SQLite database I/O, and outbound HTTPS requests.
