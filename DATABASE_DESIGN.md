# AVYX — Database Design

---

## 1. Storage Location & Engine

- **Database Engine**: SQLite 3 via `rusqlite` with the `bundled` feature flag (ensures deterministic SQLite version compiled directly into the Rust binary, independent of host OS DLL variations).
- **Physical File Location**: `%LOCALAPPDATA%\AVYX\data\avyx.db`
  - Fully isolated per Windows user profile.
  - Adheres strictly to standard Windows desktop data storage conventions.
  - Parent directory is verified and created with secure user-only permissions upon first startup.
- **Encryption at Rest**:
  - SQLite database encryption at rest is **not** claimed or simulated in this stage.
  - Data protection relies on standard Windows NTFS Access Control Lists (ACLs) isolating `%LOCALAPPDATA%` to the authenticated Windows user and Local System.

---

## 2. SQLite Schema Design

```sql
-- Pragmas applied on connection initialization
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 5000;

-- 1. Log Channel Bookmarks
-- Tracks live subscription position to ensure crash recovery and eliminate re-processing
CREATE TABLE IF NOT EXISTS event_bookmarks (
    channel_name        TEXT PRIMARY KEY NOT NULL,      -- 'Application' | 'System'
    bookmark_xml        TEXT NOT NULL,                  -- Windows EvtCreateBookmark XML string
    last_record_id      INTEGER NOT NULL DEFAULT 0,
    last_event_time     TEXT NOT NULL,                  -- ISO 8601 UTC
    updated_at          TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
);

-- 2. Normalized Windows Events
-- Stores parsed events. Deduplicated by (channel, record_id).
CREATE TABLE IF NOT EXISTS raw_events (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    channel             TEXT NOT NULL,                  -- 'Application' | 'System'
    record_id           INTEGER NOT NULL,               -- Native Windows Event Record ID
    provider_name       TEXT NOT NULL,                  -- Source / Provider (e.g. 'Application Error')
    event_id            INTEGER NOT NULL,               -- Windows Event ID (e.g. 1000)
    level               INTEGER NOT NULL,               -- 1: Critical, 2: Error, 3: Warning, 4: Info
    level_name          TEXT NOT NULL,                  -- 'Critical' | 'Error' | 'Warning' | 'Information'
    time_created        TEXT NOT NULL,                  -- ISO 8601 UTC
    computer            TEXT NOT NULL,                  -- Hostname (sanitized/local)
    message             TEXT,                           -- Formatted description string
    event_data_json     TEXT,                           -- EventData XML fields serialized as JSON
    created_at          TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
    CONSTRAINT uq_channel_record UNIQUE (channel, record_id)
);

CREATE INDEX IF NOT EXISTS idx_events_level ON raw_events(level);
CREATE INDEX IF NOT EXISTS idx_events_time ON raw_events(time_created);
CREATE INDEX IF NOT EXISTS idx_events_provider ON raw_events(provider_name);

-- 3. Incidents
-- Grouped and aggregated actionable system issues
CREATE TABLE IF NOT EXISTS incidents (
    incident_uid        TEXT PRIMARY KEY NOT NULL,      -- UUID v4
    channel             TEXT NOT NULL,
    provider_name       TEXT NOT NULL,
    event_id            INTEGER NOT NULL,
    severity            TEXT NOT NULL,                  -- 'critical' | 'error' | 'warning'
    title               TEXT NOT NULL,                  -- Human-readable incident title
    source              TEXT NOT NULL,                  -- Faulting application or driver
    summary             TEXT NOT NULL,                  -- Brief occurrence description
    first_seen          TEXT NOT NULL,                  -- ISO 8601 UTC
    last_seen           TEXT NOT NULL,                  -- ISO 8601 UTC
    occurrence_count    INTEGER NOT NULL DEFAULT 1,
    primary_event_id    INTEGER NOT NULL,               -- Foreign key to triggering raw_events
    status              TEXT NOT NULL DEFAULT 'open',   -- 'open' | 'investigating' | 'resolved' | 'dismissed'
    created_at          TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
    FOREIGN KEY (primary_event_id) REFERENCES raw_events(id) ON DELETE RESTRICT
);

CREATE INDEX IF NOT EXISTS idx_incidents_severity ON incidents(severity);
CREATE INDEX IF NOT EXISTS idx_incidents_last_seen ON incidents(last_seen);
CREATE INDEX IF NOT EXISTS idx_incidents_fingerprint ON incidents(channel, provider_name, event_id, source);

-- 4. Investigation Queue
-- Decoupled FIFO queue for AI analysis
CREATE TABLE IF NOT EXISTS investigation_queue (
    queue_id            INTEGER PRIMARY KEY AUTOINCREMENT,
    incident_uid        TEXT NOT NULL UNIQUE,
    priority            INTEGER NOT NULL DEFAULT 10,   -- Higher value = higher priority (Critical=20, Error=10, Warning=5)
    status              TEXT NOT NULL DEFAULT 'pending', -- 'pending' | 'processing' | 'completed' | 'failed'
    retry_count         INTEGER NOT NULL DEFAULT 0,
    last_error          TEXT,
    enqueued_at         TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
    FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_queue_status_prio ON investigation_queue(status, priority DESC, enqueued_at ASC);

-- 5. AI Investigations
-- Structured diagnostic results generated by AI
CREATE TABLE IF NOT EXISTS investigations (
    investigation_uid       TEXT PRIMARY KEY NOT NULL,  -- UUID v4
    incident_uid            TEXT NOT NULL UNIQUE,
    ai_model                TEXT NOT NULL,              -- e.g. 'gemini-1.5-pro'
    assessment_summary      TEXT NOT NULL,              -- Executive summary paragraph
    confidence_level        TEXT NOT NULL,              -- 'high' | 'medium' | 'low'
    confidence_reasoning    TEXT NOT NULL,
    possible_causes_json    TEXT NOT NULL,              -- Array of cause objects
    supporting_evidence_json TEXT NOT NULL,             -- Array of evidence strings
    recommended_fixes_json  TEXT NOT NULL,              -- Array of fix step objects
    limitations_disclaimer  TEXT NOT NULL,              -- Explicit uncertainty notice
    raw_prompt_tokens       INTEGER,
    raw_completion_tokens   INTEGER,
    created_at              TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
    FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid) ON DELETE CASCADE
);

-- 6. Schema Migrations History
CREATE TABLE IF NOT EXISTS schema_migrations (
    version             INTEGER PRIMARY KEY NOT NULL,
    applied_at          TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
    description         TEXT NOT NULL
);
```

---

## 3. Database Migration & Recovery Strategy

### Migration Strategy
- Migrations are version-tracked in `schema_migrations` using a linear, forward-only sequence (e.g. `001_initial_schema.sql`, `002_add_indexes.sql`).
- Upon connection opening, the Rust database module runs migrations inside a single explicit transaction (`BEGIN IMMEDIATE`).
- If any migration step fails, the entire transaction rolls back, leaving the database at its previous valid version, and the application reports the initialization failure gracefully.

### Recovery Strategy (Corruption & Crash Handling)
1. **Write-Ahead Logging (WAL)**: `PRAGMA journal_mode = WAL;` enables concurrent read and write operations without database locking issues, providing robust protection against mid-write power interruptions.
2. **Integrity Verification on Startup**:
   - At startup, the backend executes `PRAGMA quick_check;`.
   - If quick check detects unrecoverable page corruption (e.g., from physical disk faults):
     1. The corrupt file `avyx.db` is immediately closed and renamed to `avyx.db.corrupt.<timestamp>`.
     2. A fresh, clean `avyx.db` is initialized and schema migrations are re-applied.
     3. An alert is logged for user visibility.
3. **Transaction Isolation**:
   - Event persistence and bookmark updates are executed within explicit `BEGIN IMMEDIATE ... COMMIT` blocks to ensure atomic state transitions.
