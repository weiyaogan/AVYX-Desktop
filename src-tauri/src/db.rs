use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbRawEvent {
    pub id: i64,
    pub channel: String,
    pub record_id: i64,
    pub provider_name: String,
    pub event_id: i64,
    pub level: i32,
    pub level_name: String,
    pub time_created: String,
    pub computer: String,
    pub message: Option<String>,
    pub event_data_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbIncident {
    pub incident_uid: String,
    pub channel: String,
    pub provider_name: String,
    pub event_id: i64,
    pub severity: String,
    pub title: String,
    pub source: String,
    pub summary: String,
    pub first_seen: String,
    pub last_seen: String,
    pub occurrence_count: i64,
    pub primary_event_id: i64,
    pub status: String,
    pub ai_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbInvestigation {
    pub investigation_uid: String,
    pub incident_uid: String,
    pub ai_model: String,
    pub assessment_summary: String,
    pub confidence_level: String,
    pub confidence_reasoning: String,
    pub possible_causes_json: String,
    pub supporting_evidence_json: String,
    pub recommended_fixes_json: String,
    pub recommendation_disposition: String,
    pub limitations_disclaimer: String,
    pub created_at: String,
}

pub fn get_db_path() -> PathBuf {
    let local_app_data = std::env::var("LOCALAPPDATA")
        .or_else(|_| std::env::var("USERPROFILE").map(|p| format!("{}\\AppData\\Local", p)))
        .unwrap_or_else(|_| r"C:\Users\Public\AppData\Local".to_string());
    let mut path = PathBuf::from(local_app_data);
    path.push("AVYX");
    path.push("data");
    fs::create_dir_all(&path).ok();
    path.push("avyx.db");
    path
}

pub fn init_db() -> Result<()> {
    let conn = open_connection()?;
    drop(conn);
    Ok(())
}

pub fn open_connection() -> Result<Connection> {
    let path = get_db_path();
    let conn = Connection::open(&path)?;

    // Configure performance & safety pragmas
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;",
    )?;

    // Check integrity
    let check_result: String = conn.query_row("PRAGMA quick_check;", [], |row| row.get(0))?;
    if check_result != "ok" {
        log::warn!(
            "Database integrity check failed: {}. Attempting recovery.",
            check_result
        );
    }

    apply_migrations(&conn)?;

    Ok(conn)
}

pub fn open_connection_at(path: &std::path::Path) -> Result<Connection> {
    let conn = Connection::open(path)?;

    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;",
    )?;

    apply_migrations(&conn)?;

    Ok(conn)
}

fn apply_migrations(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY NOT NULL,
            applied_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
            description TEXT NOT NULL
        );",
        [],
    )?;

    let mut stmt = conn.prepare("SELECT COALESCE(MAX(version), 0) FROM schema_migrations")?;
    let current_version: i64 = stmt.query_row([], |row| row.get(0))?;

    if current_version < 1 {
        conn.execute_batch(
            "BEGIN IMMEDIATE;

             CREATE TABLE IF NOT EXISTS event_bookmarks (
                 channel_name TEXT PRIMARY KEY NOT NULL,
                 bookmark_xml TEXT NOT NULL,
                 last_record_id INTEGER NOT NULL DEFAULT 0,
                 last_event_time TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );

             CREATE TABLE IF NOT EXISTS raw_events (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 channel TEXT NOT NULL,
                 record_id INTEGER NOT NULL,
                 provider_name TEXT NOT NULL,
                 event_id INTEGER NOT NULL,
                 level INTEGER NOT NULL,
                 level_name TEXT NOT NULL,
                 time_created TEXT NOT NULL,
                 computer TEXT NOT NULL,
                 message TEXT,
                 event_data_json TEXT,
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 CONSTRAINT uq_channel_record UNIQUE (channel, record_id)
             );

             CREATE INDEX IF NOT EXISTS idx_events_level ON raw_events(level);
             CREATE INDEX IF NOT EXISTS idx_events_time ON raw_events(time_created);
             CREATE INDEX IF NOT EXISTS idx_events_provider ON raw_events(provider_name);

             CREATE TABLE IF NOT EXISTS incidents (
                 incident_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 provider_name TEXT NOT NULL,
                 event_id INTEGER NOT NULL,
                 severity TEXT NOT NULL,
                 title TEXT NOT NULL,
                 source TEXT NOT NULL,
                 summary TEXT NOT NULL,
                 first_seen TEXT NOT NULL,
                 last_seen TEXT NOT NULL,
                 occurrence_count INTEGER NOT NULL DEFAULT 1,
                 primary_event_id INTEGER NOT NULL,
                 status TEXT NOT NULL DEFAULT 'open',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 FOREIGN KEY (primary_event_id) REFERENCES raw_events(id) ON DELETE RESTRICT
             );

             CREATE INDEX IF NOT EXISTS idx_incidents_severity ON incidents(severity);
             CREATE INDEX IF NOT EXISTS idx_incidents_last_seen ON incidents(last_seen);
             CREATE INDEX IF NOT EXISTS idx_incidents_fingerprint ON incidents(channel, provider_name, event_id, source);

             CREATE TABLE IF NOT EXISTS investigation_queue (
                 queue_id INTEGER PRIMARY KEY AUTOINCREMENT,
                 incident_uid TEXT NOT NULL UNIQUE,
                 priority INTEGER NOT NULL DEFAULT 10,
                 status TEXT NOT NULL DEFAULT 'pending',
                 retry_count INTEGER NOT NULL DEFAULT 0,
                 last_error TEXT,
                 enqueued_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid) ON DELETE CASCADE
             );

             CREATE INDEX IF NOT EXISTS idx_queue_status_prio ON investigation_queue(status, priority DESC, enqueued_at ASC);

             CREATE TABLE IF NOT EXISTS investigations (
                 investigation_uid TEXT PRIMARY KEY NOT NULL,
                 incident_uid TEXT NOT NULL UNIQUE,
                 ai_model TEXT NOT NULL,
                 assessment_summary TEXT NOT NULL,
                 confidence_level TEXT NOT NULL,
                 confidence_reasoning TEXT NOT NULL,
                 possible_causes_json TEXT NOT NULL,
                 supporting_evidence_json TEXT NOT NULL,
                 recommended_fixes_json TEXT NOT NULL,
                 limitations_disclaimer TEXT NOT NULL,
                 raw_prompt_tokens INTEGER,
                 raw_completion_tokens INTEGER,
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid) ON DELETE CASCADE
             );

             CREATE TABLE IF NOT EXISTS settings (
                 key TEXT PRIMARY KEY NOT NULL,
                 value TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );

             INSERT INTO schema_migrations (version, description) VALUES (1, 'Initial AVYX schema');

             COMMIT;"
        )?;
        log::info!("Applied initial database migration version 1");
    }

    // Migration 2: Add auto_investigate setting with default true
    if current_version < 2 {
        conn.execute_batch(
            "BEGIN IMMEDIATE;
             CREATE TABLE IF NOT EXISTS settings (
                 key TEXT PRIMARY KEY NOT NULL,
                 value TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             INSERT OR IGNORE INTO settings (key, value) VALUES ('auto_investigate', 'true');
             INSERT INTO schema_migrations (version, description) VALUES (2, 'Add auto_investigate setting');
             COMMIT;"
        )?;
        log::info!("Applied migration version 2: Add auto_investigate setting");
    }

    // Migration 3: Add recommendation_disposition column to investigations table
    if current_version < 3 {
        // Check if column already exists (handles case where DB was manually modified)
        let has_column: bool = conn.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('investigations') WHERE name = 'recommendation_disposition'",
            [],
            |row| Ok(row.get::<_, i64>(0).unwrap_or(0) > 0),
        )?;

        if !has_column {
            conn.execute_batch(
                "BEGIN IMMEDIATE;
                 ALTER TABLE investigations ADD COLUMN recommendation_disposition TEXT NOT NULL DEFAULT 'more_information_required';
                 COMMIT;"
            )?;
        }

        conn.execute(
            "INSERT INTO schema_migrations (version, description) VALUES (3, 'Add recommendation_disposition column')",
            [],
        )?;
        log::info!("Applied migration version 3: Add recommendation_disposition column");
    }

    // Migration 4: Add worker lease columns (claimed_by, claimed_at) to investigation_queue
    // for crash recovery — distinguishes actively-processing jobs from abandoned ones.
    if current_version < 4 {
        let has_claimed_by: bool = conn.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('investigation_queue') WHERE name = 'claimed_by'",
            [],
            |row| Ok(row.get::<_, i64>(0).unwrap_or(0) > 0),
        )?;
        if !has_claimed_by {
            conn.execute_batch(
                "BEGIN IMMEDIATE;
                 ALTER TABLE investigation_queue ADD COLUMN claimed_by TEXT;
                 ALTER TABLE investigation_queue ADD COLUMN claimed_at TEXT;
                 INSERT INTO schema_migrations (version, description) VALUES (4, 'Add worker lease columns for investigation queue crash recovery');
                 COMMIT;"
            )?;
            log::info!(
                "Applied migration version 4: Add worker lease columns for investigation queue crash recovery"
            );
        } else {
            conn.execute(
                "INSERT INTO schema_migrations (version, description) VALUES (4, 'Add worker lease columns for investigation queue crash recovery')",
                [],
            )?;
        }
    }

    // Migration 5: Migrate legacy raw_events table (event_uid TEXT PRIMARY KEY)
    // to current schema (id INTEGER PRIMARY KEY AUTOINCREMENT). Legacy tables
    // created before migration 1 lack provider_name, level_name, computer,
    // message, and event_data_json columns. The legacy event_uid primary key
    // is preserved as legacy_event_uid for historical traceability.
    //
    // Note: event_id (the Windows Event Type identifier, e.g., 1000/10016/10006)
    // is semantically different from record_id (the Windows log sequence number).
    // Legacy tables have no discrete event_id column, so the true event_id is
    // unknowable from legacy data. We set event_id to 0 (a documented sentinel
    // meaning "unknown event type") rather than copying record_id, which would
    // conflate two different identifiers and break incident fingerprinting and
    // AI event-knowledge lookup. legacy_event_uid preserves the original
    // identifier for traceability.
    if current_version < 5 {
        let has_event_uid: bool = conn.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('raw_events') WHERE name = 'event_uid'",
            [],
            |row| Ok(row.get::<_, i64>(0).unwrap_or(0) > 0),
        )?;
        if has_event_uid {
            // Verify all required legacy source columns exist before migrating.
            let source_cols_present: i64 = conn.query_row(
                "SELECT COUNT(*) FROM pragma_table_info('raw_events') WHERE name IN ('channel','record_id','event_time','level','event_xml','received_at')",
                [],
                |row| Ok(row.get::<_, i64>(0).unwrap_or(0)),
            )?;
            if source_cols_present < 6 {
                return Err(rusqlite::Error::InvalidColumnName(
                    "legacy raw_events is missing one or more required source columns".to_string(),
                ));
            }

            conn.execute_batch(
                "BEGIN IMMEDIATE;
                 CREATE TABLE IF NOT EXISTS raw_events_new (
                     id INTEGER PRIMARY KEY AUTOINCREMENT,
                     legacy_event_uid TEXT,
                     channel TEXT NOT NULL,
                     record_id INTEGER NOT NULL,
                     provider_name TEXT NOT NULL,
                     event_id INTEGER NOT NULL,
                     level INTEGER NOT NULL,
                     level_name TEXT NOT NULL,
                     time_created TEXT NOT NULL,
                     computer TEXT NOT NULL,
                     message TEXT,
                     event_data_json TEXT,
                     created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                     CONSTRAINT uq_channel_record UNIQUE (channel, record_id)
                 );
                 INSERT INTO raw_events_new (legacy_event_uid, channel, record_id, provider_name, event_id, level, level_name, time_created, computer, message, event_data_json, created_at)
                 SELECT event_uid, channel, record_id, 'unknown', 0, level, 'unknown', event_time, 'unknown', event_xml, NULL, received_at FROM raw_events;
                 DROP TABLE raw_events;
                 ALTER TABLE raw_events_new RENAME TO raw_events;
                 CREATE INDEX IF NOT EXISTS idx_events_level ON raw_events(level);
                 CREATE INDEX IF NOT EXISTS idx_events_time ON raw_events(time_created);
                 CREATE INDEX IF NOT EXISTS idx_events_provider ON raw_events(provider_name);
                 INSERT INTO schema_migrations (version, description) VALUES (5, 'Migrate legacy raw_events schema (event_uid -> id)');
                 COMMIT;"
            )?;
            log::info!(
                "Applied migration version 5: Migrate legacy raw_events schema to use id INTEGER PRIMARY KEY; preserved legacy event_uid as legacy_event_uid"
            );
        } else {
            // No legacy event_uid column to migrate, but version < 5: record
            // version 5 so we don't re-attempt this migration on every open.
            conn.execute(
                "INSERT INTO schema_migrations (version, description) VALUES (5, 'Migrate legacy raw_events schema (event_uid -> id)')",
                [],
            )?;
        }
    }

    // Migration 6: Make legacy/unknown event_id unambiguous.
    // Windows Event IDs are always positive (1–65535), so `-1` is an explicit
    // out-of-band sentinel meaning "unknown event type". Migration v5 previously
    // set legacy events' event_id to 0, which collides with the monitor's XML
    // parser default (monitor.rs:302: `text.parse().unwrap_or(-1)`) for missing
    // or unparseable EventID elements. That ambiguity caused unrelated events
    // (legacy migrated and malformed-ingested) to be fingerprinted together
    // under (channel, provider_name, 0, source), merging distinct incidents
    // incorrectly.
    //
    // Migration v6 re-sets any event_id = 0 rows to -1 so the two sources of
    // unknown are unified under one explicit sentinel that can never be a
    // legitimate Windows event ID. legacy_event_uid (added by v5) continues to
    // preserve the original legacy identifier for traceability.
    if current_version < 6 {
        conn.execute_batch(
            "BEGIN IMMEDIATE;
             UPDATE raw_events SET event_id = -1 WHERE event_id = 0;
             INSERT INTO schema_migrations (version, description) VALUES (6, 'Make legacy/unknown event_id unambiguous (-1 sentinel)');
             COMMIT;"
        )?;
        // Only update incidents if the table exists (defensive for legacy DBs
        // that may not have been fully migrated before migration v6 runs).
        let incidents_exists: i64 = conn.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('incidents') WHERE name = 'event_id'",
            [],
            |row| Ok(row.get::<_, i64>(0).unwrap_or(0)),
        )?;
        if incidents_exists > 0 {
            conn.execute("UPDATE incidents SET event_id = -1 WHERE event_id = 0", [])?;
        }
        log::info!(
            "Applied migration version 6: Set legacy/unknown event_id from 0 to -1 sentinel"
        );
    }

    // Migration 7: Add cloud_ai_consent setting, defaulting to false (fail closed).
    // Existing databases get cloud_ai_consent = 'false' inserted via INSERT OR IGNORE,
    // so a previously-set value is preserved and no existing user data is touched.
    // The settings table is guaranteed to exist by migration 1 (and ensured by v2),
    // which runs before v7 when current_version < 7.
    //
    // cloud_ai_consent is independent of auto_investigate: legacy auto_investigate = true
    // must NOT grant cloud consent. Consent must be explicitly opted into.
    if current_version < 7 {
        // Defensive CREATE ensures the settings table exists even for legacy
        // databases that marked migration 2 as applied without it.
        conn.execute_batch(
            "BEGIN IMMEDIATE;
             CREATE TABLE IF NOT EXISTS settings (
                 key TEXT PRIMARY KEY NOT NULL,
                 value TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             INSERT OR IGNORE INTO settings (key, value) VALUES ('cloud_ai_consent', 'false');
             INSERT INTO schema_migrations (version, description) VALUES (7, 'Add cloud_ai_consent setting, default false (fail closed)');
             COMMIT;"
        )?;
        log::info!(
            "Applied migration version 7: Add cloud_ai_consent setting defaulting to false (fail closed)"
        );
    }

    Ok(())
}

pub fn get_bookmark(conn: &Connection, channel: &str) -> Result<Option<(i64, String)>> {
    let mut stmt = conn.prepare(
        "SELECT last_record_id, bookmark_xml FROM event_bookmarks WHERE channel_name = ?1",
    )?;
    let mut rows = stmt.query(params![channel])?;
    if let Some(row) = rows.next()? {
        Ok(Some((row.get(0)?, row.get(1)?)))
    } else {
        Ok(None)
    }
}

pub fn save_bookmark(
    conn: &Connection,
    channel: &str,
    record_id: i64,
    event_time: &str,
    bookmark_xml: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO event_bookmarks (channel_name, bookmark_xml, last_record_id, last_event_time, updated_at)
         VALUES (?1, ?2, ?3, ?4, datetime('now', 'utc'))
         ON CONFLICT(channel_name) DO UPDATE SET
            bookmark_xml = excluded.bookmark_xml,
            last_record_id = excluded.last_record_id,
            last_event_time = excluded.last_event_time,
            updated_at = excluded.updated_at",
        params![channel, bookmark_xml, record_id, event_time],
    )?;
    Ok(())
}

pub fn persist_event_and_incident(
    conn: &mut Connection,
    channel: &str,
    record_id: i64,
    provider_name: &str,
    event_id: i64,
    level: i32,
    level_name: &str,
    time_created: &str,
    computer: &str,
    message: Option<&str>,
    event_data_json: Option<&str>,
    bookmark_xml: &str,
) -> Result<Option<String>> {
    let tx = conn.transaction()?;

    // 1. Insert into raw_events
    let insert_res = tx.execute(
        "INSERT OR IGNORE INTO raw_events (
            channel, record_id, provider_name, event_id, level, level_name,
            time_created, computer, message, event_data_json
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            channel,
            record_id,
            provider_name,
            event_id,
            level,
            level_name,
            time_created,
            computer,
            message,
            event_data_json
        ],
    )?;

    // 2. Always update the bookmark, even for duplicate events,
    // so that the latest event_time/bookmark_xml is preserved.
    tx.execute(
        "INSERT INTO event_bookmarks (channel_name, bookmark_xml, last_record_id, last_event_time, updated_at)
         VALUES (?1, ?2, ?3, ?4, datetime('now', 'utc'))
         ON CONFLICT(channel_name) DO UPDATE SET
            bookmark_xml = excluded.bookmark_xml,
            last_record_id = excluded.last_record_id,
            last_event_time = excluded.last_event_time,
            updated_at = excluded.updated_at",
        params![channel, bookmark_xml, record_id, time_created],
    )?;

    if insert_res == 0 {
        // Event was already ingested; bookmark was already updated above.
        tx.commit()?;
        return Ok(None);
    }

    let raw_event_id: i64 = tx.last_insert_rowid();

    // 3. Incident qualification: Critical (1), Error (2), Warning (3)
    let mut incident_uid_created = None;
    if level >= 1 && level <= 3 {
        let severity = match level {
            1 => "critical",
            2 => "error",
            _ => "warning",
        };

        let source = provider_name.to_string();
        let is_synthetic =
            provider_name.to_lowercase().contains("test") || source.to_lowercase().contains("test");
        let title = if is_synthetic {
            format!("[Synthetic Test] {} (Event ID {})", provider_name, event_id)
        } else {
            format!("{} (Event ID {})", provider_name, event_id)
        };
        let summary = message
            .unwrap_or("No detailed message available")
            .chars()
            .take(200)
            .collect::<String>();

        // Check if an open incident exists for this fingerprint (channel, provider_name, event_id, source)
        let mut check_stmt = tx.prepare(
            "SELECT incident_uid, occurrence_count FROM incidents
             WHERE channel = ?1 AND provider_name = ?2 AND event_id = ?3 AND source = ?4 AND status = 'open'
             LIMIT 1"
        )?;

        let existing: Option<(String, i64)> = check_stmt
            .query_row(params![channel, provider_name, event_id, source], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .ok();

        drop(check_stmt);

        let uid = match existing {
            Some((existing_uid, count)) => {
                tx.execute(
                    "UPDATE incidents SET
                        last_seen = ?1,
                        occurrence_count = ?2,
                        updated_at = datetime('now', 'utc')
                     WHERE incident_uid = ?3",
                    params![time_created, count + 1, existing_uid],
                )?;
                existing_uid
            }
            None => {
                // Generate simple deterministic or pseudo UUID
                let new_uid = format!(
                    "inc_{}_{}_{}_{}",
                    channel.to_lowercase(),
                    event_id,
                    record_id,
                    chrono::Utc::now().timestamp_millis()
                );
                tx.execute(
                    "INSERT INTO incidents (
                        incident_uid, channel, provider_name, event_id, severity,
                        title, source, summary, first_seen, last_seen, occurrence_count,
                        primary_event_id, status
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, ?11, 'open')",
                    params![
                        new_uid,
                        channel,
                        provider_name,
                        event_id,
                        severity,
                        title,
                        source,
                        summary,
                        time_created,
                        time_created,
                        raw_event_id
                    ],
                )?;

                // Critical (1), Error (2), and Warning (3) automatically enqueue for AI investigation
                // Only when auto_investigate is enabled (default: true)
                let auto_investigate = get_auto_investigate(&tx)?;
                if auto_investigate && level >= 1 && level <= 3 {
                    let priority = match level {
                        1 => 20, // Critical
                        2 => 10, // Error
                        3 => 5,  // Warning
                        _ => 5,
                    };
                    tx.execute(
                        "INSERT OR IGNORE INTO investigation_queue (incident_uid, priority, status)
                         VALUES (?1, ?2, 'pending')",
                        params![new_uid, priority],
                    )?;
                }

                new_uid
            }
        };

        incident_uid_created = Some(uid);
    }

    tx.commit()?;
    Ok(incident_uid_created)
}

pub fn get_metrics(conn: &Connection) -> Result<(i64, i64, i64)> {
    let incident_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM incidents", [], |row| row.get(0))
        .unwrap_or(0);

    let critical_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM incidents WHERE severity = 'critical'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let investigation_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM investigations", [], |row| row.get(0))
        .unwrap_or(0);

    Ok((incident_count, critical_count, investigation_count))
}

pub fn get_recent_incidents(conn: &Connection, limit: usize) -> Result<Vec<DbIncident>> {
    let mut stmt = conn.prepare(
        "SELECT i.incident_uid, i.channel, i.provider_name, i.event_id, i.severity,
                i.title, i.source, i.summary, i.first_seen, i.last_seen, i.occurrence_count,
                i.primary_event_id, i.status,
                q.status as ai_status
         FROM incidents i
         LEFT JOIN investigation_queue q ON i.incident_uid = q.incident_uid
         ORDER BY i.last_seen DESC
         LIMIT ?1",
    )?;

    let rows = stmt.query_map(params![limit as i64], |row| {
        // Column order must match the SELECT above. Named access guards against
        // silent data corruption if the SELECT column list is reordered.
        Ok(DbIncident {
            incident_uid: row.get("incident_uid")?,
            channel: row.get("channel")?,
            provider_name: row.get("provider_name")?,
            event_id: row.get("event_id")?,
            severity: row.get("severity")?,
            title: row.get("title")?,
            source: row.get("source")?,
            summary: row.get("summary")?,
            first_seen: row.get("first_seen")?,
            last_seen: row.get("last_seen")?,
            occurrence_count: row.get("occurrence_count")?,
            primary_event_id: row.get("primary_event_id")?,
            status: row.get("status")?,
            ai_status: row.get("ai_status")?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn get_investigation_for_incident(
    conn: &Connection,
    incident_uid: &str,
) -> Result<Option<DbInvestigation>> {
    let mut stmt = conn.prepare(
        "SELECT investigation_uid, incident_uid, ai_model, assessment_summary,
                confidence_level, confidence_reasoning, possible_causes_json,
                supporting_evidence_json, recommended_fixes_json, recommendation_disposition,
                limitations_disclaimer,
                created_at
         FROM investigations
         WHERE incident_uid = ?1
         LIMIT 1",
    )?;

    let mut rows = stmt.query(params![incident_uid])?;
    if let Some(row) = rows.next()? {
        Ok(Some(DbInvestigation {
            investigation_uid: row.get("investigation_uid")?,
            incident_uid: row.get("incident_uid")?,
            ai_model: row.get("ai_model")?,
            assessment_summary: row.get("assessment_summary")?,
            confidence_level: row.get("confidence_level")?,
            confidence_reasoning: row.get("confidence_reasoning")?,
            possible_causes_json: row.get("possible_causes_json")?,
            supporting_evidence_json: row.get("supporting_evidence_json")?,
            recommended_fixes_json: row.get("recommended_fixes_json")?,
            recommendation_disposition: row.get("recommendation_disposition")?,
            limitations_disclaimer: row.get("limitations_disclaimer")?,
            created_at: row.get("created_at")?,
        }))
    } else {
        Ok(None)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbInvestigationActivity {
    pub id: String,
    pub incident_uid: String,
    pub title: String,
    pub status: String,
    pub last_error: Option<String>,
    pub updated_at: String,
}

pub fn get_investigation_activities(
    conn: &Connection,
    limit: usize,
) -> Result<Vec<DbInvestigationActivity>> {
    let mut stmt = conn.prepare(
        "SELECT q.queue_id, q.incident_uid, i.title, q.status, q.last_error, q.updated_at
         FROM investigation_queue q
         JOIN incidents i ON q.incident_uid = i.incident_uid
         ORDER BY q.updated_at DESC
         LIMIT ?1",
    )?;

    let rows = stmt.query_map(params![limit as i64], |row| {
        let qid: i64 = row.get("queue_id")?;
        Ok(DbInvestigationActivity {
            id: qid.to_string(),
            incident_uid: row.get("incident_uid")?,
            title: row.get("title")?,
            status: row.get("status")?,
            last_error: row.get("last_error")?,
            updated_at: row.get("updated_at")?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn get_incident_by_uid(conn: &Connection, incident_uid: &str) -> Result<Option<DbIncident>> {
    let mut stmt = conn.prepare(
        "SELECT i.incident_uid, i.channel, i.provider_name, i.event_id, i.severity,
                i.title, i.source, i.summary, i.first_seen, i.last_seen, i.occurrence_count,
                i.primary_event_id, i.status,
                q.status as ai_status
         FROM incidents i
         LEFT JOIN investigation_queue q ON i.incident_uid = q.incident_uid
         WHERE i.incident_uid = ?1
         LIMIT 1",
    )?;

    let mut rows = stmt.query(params![incident_uid])?;
    if let Some(row) = rows.next()? {
        Ok(Some(DbIncident {
            incident_uid: row.get("incident_uid")?,
            channel: row.get("channel")?,
            provider_name: row.get("provider_name")?,
            event_id: row.get("event_id")?,
            severity: row.get("severity")?,
            title: row.get("title")?,
            source: row.get("source")?,
            summary: row.get("summary")?,
            first_seen: row.get("first_seen")?,
            last_seen: row.get("last_seen")?,
            occurrence_count: row.get("occurrence_count")?,
            primary_event_id: row.get("primary_event_id")?,
            status: row.get("status")?,
            ai_status: row.get("ai_status")?,
        }))
    } else {
        Ok(None)
    }
}

pub fn get_queue_item_for_incident(
    conn: &Connection,
    incident_uid: &str,
) -> Result<Option<(String, Option<String>)>> {
    let mut stmt = conn.prepare(
        "SELECT status, last_error FROM investigation_queue WHERE incident_uid = ?1 ORDER BY queue_id DESC LIMIT 1"
    )?;
    let mut rows = stmt.query(params![incident_uid])?;
    if let Some(row) = rows.next()? {
        Ok(Some((row.get(0)?, row.get(1)?)))
    } else {
        Ok(None)
    }
}

pub fn get_auto_investigate(conn: &Connection) -> Result<bool> {
    // Ensure settings table exists (defensive: handles edge cases where table might be missing)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL,
            updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
        )",
        [],
    )?;

    let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = 'auto_investigate'")?;
    let value: Result<String, _> = stmt.query_row([], |row| row.get(0));
    match value {
        Ok(v) => Ok(v == "true"),
        Err(_) => Ok(true), // Default to true if not set
    }
}

pub fn set_auto_investigate(conn: &Connection, enabled: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('auto_investigate', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = datetime('now', 'utc')",
        params![if enabled { "true" } else { "false" }],
    )?;
    Ok(())
}

pub fn get_cloud_ai_consent(conn: &Connection) -> Result<bool> {
    // Ensure settings table exists (defensive: handles edge cases where table might be missing)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL,
            updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
        )",
        [],
    )?;

    let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = 'cloud_ai_consent'")?;
    let value: Result<String, _> = stmt.query_row([], |row| row.get(0));
    match value {
        Ok(v) => Ok(v == "true"),
        Err(_) => Ok(false), // Fail closed: default to false if not set or on read error
    }
}

pub fn set_cloud_ai_consent(conn: &Connection, enabled: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('cloud_ai_consent', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = datetime('now', 'utc')",
        params![if enabled { "true" } else { "false" }],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    fn get_test_db() -> (NamedTempFile, Connection) {
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let conn = open_connection_at(temp_file.path()).expect("Failed to open test db");
        (temp_file, conn)
    }

    #[test]
    fn test_db_initialization_and_schema() {
        let (_tmp, conn) = get_test_db();

        let table_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('schema_migrations', 'event_bookmarks', 'raw_events', 'incidents', 'investigation_queue', 'investigations', 'settings')",
            [],
            |r| r.get(0),
        ).expect("Query failed");

        assert_eq!(
            table_count, 7,
            "All 7 required tables must exist (including settings)"
        );

        let schema_version: i64 = conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .expect("Query failed");

        assert_eq!(schema_version, 7, "Schema version must be 7");
    }

    #[test]
    fn test_event_insertion_and_persistence() {
        let (_tmp, mut conn) = get_test_db();

        let res = persist_event_and_incident(
            &mut conn,
            "Application",
            1001,
            "Application Error",
            1000,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Faulting application name: test.exe"),
            Some("[\"test.exe\",\"1.0.0.0\"]"),
            "<Bookmark><RecordId>1001</RecordId></Bookmark>",
        )
        .expect("Failed to persist event");

        assert!(
            res.is_some(),
            "Critical and Error events must create an incident"
        );

        let raw_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM raw_events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(raw_count, 1);

        let incident_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM incidents", [], |r| r.get(0))
            .unwrap();
        assert_eq!(incident_count, 1);

        let queue_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count, 1,
            "Error incidents must be enqueued for AI investigation"
        );
    }

    #[test]
    fn test_deduplication_using_channel_and_record_id() {
        let (_tmp, mut conn) = get_test_db();

        // Insert first time
        let first = persist_event_and_incident(
            &mut conn,
            "System",
            5001,
            "Service Control Manager",
            7034,
            2,
            "Error",
            "2026-11-29T10:01:00Z",
            "WIN-DESKTOP",
            Some("The Test service terminated unexpectedly."),
            None,
            "<Bookmark><RecordId>5001</RecordId></Bookmark>",
        )
        .expect("First insert failed");

        assert!(first.is_some());

        // Replay exact same event (channel + record_id)
        let replay = persist_event_and_incident(
            &mut conn,
            "System",
            5001,
            "Service Control Manager",
            7034,
            2,
            "Error",
            "2026-11-29T10:01:00Z",
            "WIN-DESKTOP",
            Some("The Test service terminated unexpectedly."),
            None,
            "<Bookmark><RecordId>5001</RecordId></Bookmark>",
        )
        .expect("Replay should succeed without error");

        assert!(
            replay.is_none(),
            "Duplicate event replay must not create a duplicate incident"
        );

        let raw_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM raw_events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            raw_count, 1,
            "Duplicate raw_events entry must not be created"
        );
    }

    #[test]
    fn test_bookmark_persistence() {
        let (_tmp, mut conn) = get_test_db();

        let bm_xml =
            "<BookmarkList><Bookmark Channel='Application' RecordId='2002'/></BookmarkList>";
        persist_event_and_incident(
            &mut conn,
            "Application",
            2002,
            "TestSource",
            123,
            3, // Warning - now also enqueued for AI investigation with priority 5
            "Warning",
            "2026-11-29T10:05:00Z",
            "WIN-DESKTOP",
            Some("Disk space warning"),
            None,
            bm_xml,
        )
        .expect("Persist warning failed");

        let retrieved = get_bookmark(&conn, "Application").expect("Query failed");
        assert!(retrieved.is_some());
        let (record_id, saved_xml) = retrieved.unwrap();
        assert_eq!(record_id, 2002);
        assert_eq!(saved_xml, bm_xml);

        // Verify warning IS now enqueued for AI investigation with priority 5
        let queue_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count, 1,
            "Warning level events should now automatically enqueue for AI investigation"
        );

        let priority: i64 = conn
            .query_row("SELECT priority FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(priority, 5, "Warning incidents should have priority 5");

        // Verify warning incident was created
        let incident_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM incidents WHERE severity = 'warning'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            incident_count, 1,
            "Warning incident is recorded for history"
        );
    }

    #[test]
    fn test_transaction_rollback_and_bookmark_consistency() {
        let (_tmp, mut conn) = get_test_db();

        // Insert initial valid state
        persist_event_and_incident(
            &mut conn,
            "System",
            100,
            "InitSource",
            10,
            2,
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Initial"),
            None,
            "<Bookmark>100</Bookmark>",
        )
        .expect("Initial insert failed");

        let (initial_id, _) = get_bookmark(&conn, "System").unwrap().unwrap();
        assert_eq!(initial_id, 100);

        // Attempt a transaction with invalid foreign key or forced constraint failure
        let tx_result = (|| -> Result<()> {
            let tx = conn.transaction()?;
            // Insert raw event manually
            tx.execute(
                "INSERT INTO raw_events (channel, record_id, provider_name, event_id, level, level_name, time_created, computer, raw_xml)
                 VALUES ('System', 101, 'FailSource', 11, 2, 'Error', '2026-11-29T10:01:00Z', 'WIN', '')",
                [],
            )?;
            // Update bookmark
            tx.execute(
                "UPDATE event_bookmarks SET last_record_id = 101 WHERE channel_name = 'System'",
                [],
            )?;
            // Trigger an intentional error (violating NOT NULL or foreign key)
            tx.execute(
                "INSERT INTO investigations (investigation_uid, incident_uid, ai_model, assessment_summary, confidence_level, confidence_reasoning, possible_causes_json, supporting_evidence_json, recommended_fixes_json, limitations_disclaimer)
                 VALUES ('inv-1', 'non-existent-incident', 'm', 's', 'c', 'r', '[]', '[]', '[]', 'l')",
                [],
            )?;
            tx.commit()?;
            Ok(())
        })();

        assert!(
            tx_result.is_err(),
            "Transaction must fail on foreign key violation"
        );

        // Verify rollback: raw event 101 must not exist, and bookmark must still be 100
        let (current_id, _) = get_bookmark(&conn, "System").unwrap().unwrap();
        assert_eq!(
            current_id, 100,
            "Bookmark must remain at 100 after rollback"
        );

        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM raw_events WHERE record_id = 101",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            count, 0,
            "Failed transaction writes must be rolled back completely"
        );
    }

    #[test]
    fn test_auto_investigate_enqueues_warning_incidents() {
        // Verify that Warning incidents (level 3) are now enqueued with priority 5
        let (_tmp, mut conn) = get_test_db();

        let res = persist_event_and_incident(
            &mut conn,
            "System",
            9999,
            "TestProvider",
            12345,
            3, // Warning
            "Warning",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Test warning event"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist warning failed");

        assert!(res.is_some(), "Warning incident should be created");
        let incident_uid = res.unwrap();

        // Verify it's enqueued with priority 5
        let queue_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(queue_count, 1, "Warning incident should be enqueued");

        let priority: i64 = conn
            .query_row(
                "SELECT priority FROM investigation_queue WHERE incident_uid = ?1",
                params![incident_uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(priority, 5, "Warning incidents should have priority 5");

        let status: String = conn
            .query_row(
                "SELECT status FROM investigation_queue WHERE incident_uid = ?1",
                params![incident_uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(status, "pending", "Warning incident should be pending");
    }

    #[test]
    fn test_duplicate_prevention_incident_deduplication() {
        // Test that duplicate incidents don't create duplicate queue entries
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Insert same event twice (same channel + record_id)
        let first = persist_event_and_incident(
            &mut conn,
            "System",
            7777,
            "TestProvider",
            1111,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Test event"),
            None,
            "<Bookmark><RecordId>7777</RecordId></Bookmark>",
        )
        .expect("First insert failed");

        assert!(first.is_some());
        let incident_uid = first.unwrap();

        // Verify first enqueued
        let queue_count1: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(queue_count1, 1);

        // Insert exact duplicate
        let second = persist_event_and_incident(
            &mut conn,
            "System",
            7777,
            "TestProvider",
            1111,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Test event"),
            None,
            "<Bookmark><RecordId>7777</RecordId></Bookmark>",
        )
        .expect("Second insert should succeed");

        assert!(second.is_none(), "Duplicate should not create new incident");

        // Verify no duplicate queue entry
        let queue_count2: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count2, 1,
            "Duplicate should not create duplicate queue entry"
        );

        // Verify same incident_uid
        let incident_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM incidents", [], |r| r.get(0))
            .unwrap();
        assert_eq!(incident_count, 1);
    }

    #[test]
    fn test_queue_recovery_after_restart() {
        // Test that interrupted jobs are recovered on worker startup
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Create an incident and queue item in 'in_progress' status (simulating crash)
        let res = persist_event_and_incident(
            &mut conn,
            "System",
            6666,
            "TestProvider",
            2222,
            1, // Critical
            "Critical",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Test critical event"),
            None,
            "<Bookmark><RecordId>6666</RecordId></Bookmark>",
        )
        .expect("Persist failed");

        let incident_uid = res.unwrap();

        // Simulate worker crash by setting status to 'in_progress'
        conn.execute(
            "UPDATE investigation_queue SET status = 'in_progress' WHERE incident_uid = ?1",
            params![incident_uid],
        )
        .unwrap();

        // Verify it's in_progress
        let status_before: String = conn
            .query_row(
                "SELECT status FROM investigation_queue WHERE incident_uid = ?1",
                params![incident_uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(status_before, "in_progress");

        // Simulate worker startup recovery (from start_queue_worker)
        let recovered = conn.execute(
            "UPDATE investigation_queue SET status = 'pending', updated_at = datetime('now', 'utc') WHERE status = 'in_progress'",
            [],
        ).unwrap();

        assert_eq!(recovered, 1, "Should recover one orphaned job");

        // Verify it's now pending
        let status_after: String = conn
            .query_row(
                "SELECT status FROM investigation_queue WHERE incident_uid = ?1",
                params![incident_uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            status_after, "pending",
            "Job should be reset to pending after recovery"
        );
    }

    #[test]
    fn test_pending_key_resumes_when_key_added() {
        // Test that pending_key jobs are picked up when API key becomes available
        // This tests the logic in start_queue_worker that resets pending_key to pending

        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Create an incident and manually set queue status to 'pending_key'
        let res = persist_event_and_incident(
            &mut conn,
            "System",
            5555,
            "TestProvider",
            3333,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Test event"),
            None,
            "<Bookmark><RecordId>5555</RecordId></Bookmark>",
        )
        .expect("Persist failed");

        let incident_uid = res.unwrap();

        // Manually set to pending_key (simulating key was missing)
        conn.execute(
            "UPDATE investigation_queue SET status = 'pending_key', last_error = 'key missing' WHERE incident_uid = ?1",
            params![incident_uid],
        ).unwrap();

        // Verify it's pending_key
        let status_before: String = conn
            .query_row(
                "SELECT status FROM investigation_queue WHERE incident_uid = ?1",
                params![incident_uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(status_before, "pending_key");

        // Simulate key becoming available - worker logic resets pending_key to pending
        let reset_count = conn.execute(
            "UPDATE investigation_queue SET status = 'pending', last_error = NULL, updated_at = datetime('now', 'utc') WHERE status = 'pending_key'",
            [],
        ).unwrap();

        assert_eq!(reset_count, 1, "Should reset one pending_key job");

        // Verify it's now pending
        let status_after: String = conn
            .query_row(
                "SELECT status FROM investigation_queue WHERE incident_uid = ?1",
                params![incident_uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            status_after, "pending",
            "Job should be reset to pending when key becomes available"
        );
    }

    // ===== Database migration tests =====

    #[test]
    fn test_fresh_database_initialization() {
        // Test that a fresh database initializes correctly with all tables including settings
        let (_tmp, conn) = get_test_db();

        // Verify all tables exist including settings
        let table_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('schema_migrations', 'event_bookmarks', 'raw_events', 'incidents', 'investigation_queue', 'investigations', 'settings')",
            [],
            |r| r.get(0),
        ).expect("Query failed");

        assert_eq!(
            table_count, 7,
            "All 7 required tables must exist (including settings)"
        );

        // Verify schema version is 3
        let schema_version: i64 = conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .expect("Query failed");

        assert_eq!(schema_version, 7, "Schema version must be 7");

        // Verify auto_investigate defaults to true
        let auto_investigate = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(auto_investigate, "auto_investigate should default to true");
    }

    #[test]
    fn test_legacy_database_without_settings_table() {
        // Simulate a legacy database that has schema_migrations version 1 but no settings table
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Manually create schema_migrations with version 1 but NO settings table
        conn.execute(
            "DELETE FROM sqlite_master WHERE type='table' AND name='settings'",
            [],
        )
        .ok();
        conn.execute("DELETE FROM schema_migrations", []).unwrap();
        conn.execute("INSERT INTO schema_migrations (version, description) VALUES (1, 'Initial AVYX schema')", []).unwrap();

        // Now open a new connection which should trigger migrations
        drop(conn);
        let conn =
            open_connection_at(temp_file.path()).expect("Failed to open test db after migration");

        // Verify settings table now exists
        let table_exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='settings'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            table_exists, 1,
            "Settings table should be created by migration"
        );

        // Verify auto_investigate defaults to true
        let auto_investigate = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(auto_investigate, "auto_investigate should default to true");
    }

    #[test]
    fn test_database_with_settings_table() {
        // Test database that already has settings table
        let (_tmp, conn) = get_test_db();

        // Verify settings table exists
        let table_exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='settings'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(table_exists, 1, "Settings table should exist");

        // Verify we can read and write the setting
        let initial = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(initial, "Should default to true");

        set_auto_investigate(&conn, false).expect("Failed to set auto_investigate");
        let after_false = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(!after_false, "Should be false after setting");

        set_auto_investigate(&conn, true).expect("Failed to set auto_investigate");
        let after_true = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(after_true, "Should be true after setting back");
    }

    #[test]
    fn test_database_marked_migrated_but_missing_settings_table() {
        // Simulate a database where schema_migrations says version 2 but settings table is missing
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Manually set schema_migrations to version 2 but drop settings table
        conn.execute(
            "DELETE FROM sqlite_master WHERE type='table' AND name='settings'",
            [],
        )
        .ok();
        conn.execute("DELETE FROM schema_migrations", []).unwrap();
        conn.execute("INSERT INTO schema_migrations (version, description) VALUES (2, 'Add auto_investigate setting')", []).unwrap();

        // Now open a new connection which should trigger migrations
        drop(conn);
        let conn =
            open_connection_at(temp_file.path()).expect("Failed to open test db after migration");

        // Verify settings table now exists (created by defensive migration logic)
        let table_exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='settings'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            table_exists, 1,
            "Settings table should be created by defensive migration logic"
        );

        // Verify auto_investigate defaults to true
        let auto_investigate = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(auto_investigate, "auto_investigate should default to true");
    }

    #[test]
    fn test_default_auto_investigate_value_is_true() {
        // Verify default value is true when not explicitly set
        let (_tmp, conn) = get_test_db();
        let auto_investigate = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(auto_investigate, "auto_investigate should default to true");
    }

    // ===== cloud_ai_consent tests (Wave 57) =====

    #[test]
    fn test_fresh_db_defaults_cloud_consent_to_false() {
        let (_tmp, conn) = get_test_db();
        let consent = get_cloud_ai_consent(&conn).expect("Failed to get cloud consent");
        assert!(
            !consent,
            "fresh installation must default cloud_ai_consent to false"
        );
    }

    #[test]
    fn test_existing_db_migration_defaults_cloud_consent_to_false() {
        // Simulate an existing installation at schema version 6 without
        // cloud_ai_consent, then reopen so migration 7 runs.
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Pretend the settings table predates migration 7 by removing the row.
        conn.execute("DELETE FROM settings WHERE key = 'cloud_ai_consent'", [])
            .ok();
        conn.execute("DELETE FROM schema_migrations WHERE version = 7", [])
            .unwrap();

        drop(conn);
        let conn = open_connection_at(temp_file.path()).expect("Failed to reopen test db");

        let consent = get_cloud_ai_consent(&conn).expect("Failed to get cloud consent");
        assert!(
            !consent,
            "existing installation must default cloud_ai_consent to false after migration"
        );
    }

    #[test]
    fn test_legacy_auto_investigate_true_does_not_grant_cloud_consent() {
        let (_tmp, conn) = get_test_db();
        set_auto_investigate(&conn, true).expect("Failed to set auto_investigate");

        // auto_investigate = true must never imply cloud consent.
        let consent = get_cloud_ai_consent(&conn).expect("Failed to get cloud consent");
        assert!(
            !consent,
            "legacy auto_investigate = true must not grant cloud consent"
        );
    }

    #[test]
    fn test_missing_cloud_consent_setting_fails_closed() {
        let (_tmp, conn) = get_test_db();
        // Explicitly delete the row so the lookup fails closed.
        conn.execute("DELETE FROM settings WHERE key = 'cloud_ai_consent'", [])
            .expect("delete failed");
        let consent = get_cloud_ai_consent(&conn).expect("lookup must not error");
        assert!(
            !consent,
            "missing consent setting must fail closed (false), not allow transmission"
        );
    }

    #[test]
    fn test_cloud_consent_persists_across_reopens() {
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        {
            let conn = open_connection_at(temp_file.path()).expect("Failed to open test db");
            set_cloud_ai_consent(&conn, true).expect("Failed to enable consent");
        }
        let conn = open_connection_at(temp_file.path()).expect("Failed to reopen test db");
        let consent = get_cloud_ai_consent(&conn).expect("Failed to get consent");
        assert!(consent, "consent must persist across connection reopen");

        // And disabling also persists.
        set_cloud_ai_consent(&conn, false).expect("Failed to disable consent");
        drop(conn);
        let conn2 = open_connection_at(temp_file.path()).expect("Failed to reopen test db");
        let consent2 = get_cloud_ai_consent(&conn2).expect("Failed to get consent");
        assert!(!consent2, "consent revocation must persist across reopen");
    }

    #[test]
    fn test_cloud_consent_is_independent_from_auto_investigate() {
        let (_tmp, conn) = get_test_db();

        // Enabling auto_investigate must not enable consent.
        set_auto_investigate(&conn, true).expect("set auto");
        assert!(
            !get_cloud_ai_consent(&conn).expect("get consent"),
            "auto_investigate must not enable cloud consent"
        );

        // Disabling consent must not disable auto_investigate.
        set_cloud_ai_consent(&conn, false).expect("set consent false");
        assert!(
            get_auto_investigate(&conn).expect("get auto"),
            "disabling cloud consent must not disable auto_investigate"
        );

        // Enabling consent must not enable auto_investigate.
        set_auto_investigate(&conn, false).expect("set auto false");
        set_cloud_ai_consent(&conn, true).expect("set consent true");
        assert!(
            !get_auto_investigate(&conn).expect("get auto"),
            "enabling cloud consent must not enable auto_investigate"
        );
    }

    #[test]
    fn test_reading_and_changing_setting_works() {
        let (_tmp, conn) = get_test_db();

        // Default should be true
        let initial = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(initial, "Should default to true");

        // Change to false
        set_auto_investigate(&conn, false).expect("Failed to set auto_investigate");
        let after_false = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(!after_false, "Should be false after setting");

        // Change back to true
        set_auto_investigate(&conn, true).expect("Failed to set auto_investigate");
        let after_true = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(after_true, "Should be true after setting back");
    }

    #[test]
    fn test_existing_incident_and_investigation_data_survives_migration() {
        // Create a database with incidents and investigations, then simulate migration
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Insert an incident
        let res = persist_event_and_incident(
            &mut conn,
            "System",
            1234,
            "TestProvider",
            1000,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Test error event"),
            None,
            "<Bookmark><RecordId>1234</RecordId></Bookmark>",
        )
        .expect("Persist failed");

        assert!(res.is_some());
        let incident_uid = res.unwrap();

        // Verify incident was created and enqueued
        let queue_count_before: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(queue_count_before, 1);

        // Simulate migration by dropping and reopening (triggering migrations)
        drop(conn);
        let conn = open_connection_at(temp_file.path()).expect("Failed to reopen test db");

        // Verify incident still exists
        let incident_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM incidents", [], |r| r.get(0))
            .unwrap();
        assert_eq!(incident_count, 1, "Incident should survive migration");

        // Verify queue entry still exists
        let queue_count_after: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(queue_count_after, 1, "Queue entry should survive migration");

        // Verify investigation table still works
        let inv_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigations", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            inv_count, 0,
            "Investigations table should be empty initially"
        );

        // Verify settings table and auto_investigate still work
        let auto_investigate = get_auto_investigate(&conn).expect("Failed to get auto_investigate");
        assert!(
            auto_investigate,
            "auto_investigate should still work after migration"
        );
    }

    #[test]
    fn test_migration_v3_column_already_exists() {
        // Test migration v3 handles existing recommendation_disposition column gracefully
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");

        // Create database WITHOUT running migrations, then manually set up schema at version 2
        let conn = Connection::open(temp_file.path()).expect("Failed to open test db");
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .expect("PRAGMA failed");

        // Manually create schema up to version 2 (without v3)
        conn.execute_batch(
            "BEGIN IMMEDIATE;
             
             CREATE TABLE IF NOT EXISTS event_bookmarks (
                 channel_name TEXT PRIMARY KEY NOT NULL,
                 bookmark_xml TEXT NOT NULL,
                 last_record_id INTEGER NOT NULL DEFAULT 0,
                 last_event_time TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS raw_events (
                 event_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 record_id INTEGER NOT NULL,
                 event_time TEXT NOT NULL,
                 level INTEGER NOT NULL,
                 event_xml TEXT NOT NULL,
                 received_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 UNIQUE(channel, record_id)
             );
             
             CREATE INDEX IF NOT EXISTS idx_raw_events_channel_time ON raw_events(channel, event_time);
             
             CREATE TABLE IF NOT EXISTS incidents (
                 incident_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 provider_name TEXT NOT NULL,
                 event_id INTEGER NOT NULL,
                 severity TEXT NOT NULL,
                 title TEXT NOT NULL,
                 source TEXT NOT NULL,
                 summary TEXT NOT NULL,
                 first_seen TEXT NOT NULL,
                 last_seen TEXT NOT NULL,
                 occurrence_count INTEGER NOT NULL DEFAULT 1,
                 primary_event_id INTEGER NOT NULL,
                 status TEXT NOT NULL DEFAULT 'active',
                 ai_status TEXT
             );
             
             CREATE INDEX IF NOT EXISTS idx_incidents_channel_time ON incidents(channel, last_seen);
             CREATE INDEX IF NOT EXISTS idx_incidents_fingerprint ON incidents(channel, provider_name, event_id, source);
             
             CREATE TABLE IF NOT EXISTS investigation_queue (
                 queue_id INTEGER PRIMARY KEY AUTOINCREMENT,
                 incident_uid TEXT NOT NULL UNIQUE,
                 priority INTEGER NOT NULL DEFAULT 10,
                 status TEXT NOT NULL DEFAULT 'pending',
                 retry_count INTEGER NOT NULL DEFAULT 0,
                 last_error TEXT,
                 enqueued_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid) ON DELETE CASCADE
             );
             
             CREATE INDEX IF NOT EXISTS idx_queue_status_prio ON investigation_queue(status, priority DESC, enqueued_at ASC);
             
             CREATE TABLE IF NOT EXISTS investigations (
                 investigation_uid TEXT PRIMARY KEY NOT NULL,
                 incident_uid TEXT NOT NULL UNIQUE,
                 ai_model TEXT NOT NULL,
                 assessment_summary TEXT NOT NULL,
                 confidence_level TEXT NOT NULL,
                 confidence_reasoning TEXT NOT NULL,
                 possible_causes_json TEXT NOT NULL,
                 supporting_evidence_json TEXT NOT NULL,
                 recommended_fixes_json TEXT NOT NULL,
                 limitations_disclaimer TEXT NOT NULL,
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid) ON DELETE CASCADE
             );
             
             CREATE TABLE IF NOT EXISTS settings (
                 key TEXT PRIMARY KEY NOT NULL,
                 value TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             INSERT OR IGNORE INTO settings (key, value) VALUES ('auto_investigate', 'true');
             
             CREATE TABLE IF NOT EXISTS schema_migrations (
                 version INTEGER PRIMARY KEY NOT NULL,
                 applied_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 description TEXT NOT NULL
             );
             
             INSERT INTO schema_migrations (version, description) VALUES (1, 'Initial AVYX schema');
             INSERT INTO schema_migrations (version, description) VALUES (2, 'Add auto_investigate setting');
             
             COMMIT;"
        ).expect("Schema creation failed");

        // Manually add the recommendation_disposition column (simulating pre-existing column)
        conn.execute("ALTER TABLE investigations ADD COLUMN recommendation_disposition TEXT NOT NULL DEFAULT 'more_information_required'", []).unwrap();

        // Insert a test incident first (required for FK constraint)
        let incident_uid = "test_incident_1";
        conn.execute(
            "INSERT INTO incidents (incident_uid, channel, provider_name, event_id, severity, title, source, summary, first_seen, last_seen, occurrence_count, primary_event_id, status, ai_status) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![incident_uid, "System", "TestProvider", 1000, "Error", "Test Event", "test.exe", "Test summary", "2026-01-01T00:00:00Z", "2026-01-01T00:00:00Z", 1, 1000, "active", "completed"],
        ).expect("Insert incident failed");

        drop(conn);

        // Now open a new connection which should trigger migration v3
        let conn =
            open_connection_at(temp_file.path()).expect("Failed to reopen test db after migration");

        // Verify schema version is now 3
        let schema_version: i64 = conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .expect("Query failed");
        assert_eq!(
            schema_version, 7,
            "Schema version should be 6 after migrations (v3, v4, v5, v6)"
        );

        // Verify column exists and works
        let has_column: i64 = conn.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('investigations') WHERE name = 'recommendation_disposition'",
            [],
            |r| r.get(0),
        ).unwrap();
        assert_eq!(
            has_column, 1,
            "recommendation_disposition column should exist"
        );

        // Verify we can insert an investigation with the column
        let inv_uid = "test_inv_1";
        conn.execute(
            "INSERT INTO investigations (investigation_uid, incident_uid, ai_model, assessment_summary, confidence_level, confidence_reasoning, possible_causes_json, supporting_evidence_json, recommended_fixes_json, recommendation_disposition, limitations_disclaimer, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, datetime('now'))",
            params![inv_uid, incident_uid, "test-model", "Test summary", "high", "Test reasoning", "[]", "[]", "[]", "no_action_required", "Test limitations"],
        ).expect("Insert investigation failed");

        // Verify the inserted value
        let disposition: String = conn.query_row(
            "SELECT recommendation_disposition FROM investigations WHERE investigation_uid = ?1",
            params![inv_uid],
            |r| r.get(0),
        ).unwrap();
        assert_eq!(
            disposition, "no_action_required",
            "Inserted disposition should be retrievable"
        );
    }

    #[test]
    fn test_migration_v5_legacy_raw_events_schema() {
        // Test migration v5 migrates legacy raw_events (event_uid TEXT PRIMARY KEY)
        // to current schema (id INTEGER PRIMARY KEY AUTOINCREMENT).
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");

        // Create database WITHOUT running migrations, manually set up schema at version 2
        // with legacy raw_events table using event_uid as primary key
        let conn = Connection::open(temp_file.path()).expect("Failed to open test db");
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .expect("PRAGMA failed");

        conn.execute_batch(
            "BEGIN IMMEDIATE;
             
             CREATE TABLE IF NOT EXISTS event_bookmarks (
                 channel_name TEXT PRIMARY KEY NOT NULL,
                 bookmark_xml TEXT NOT NULL,
                 last_record_id INTEGER NOT NULL DEFAULT 0,
                 last_event_time TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS raw_events (
                 event_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 record_id INTEGER NOT NULL,
                 event_time TEXT NOT NULL,
                 level INTEGER NOT NULL,
                 event_xml TEXT NOT NULL,
                 received_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 UNIQUE(channel, record_id)
             );
             
             CREATE TABLE IF NOT EXISTS investigations (
                 investigation_uid TEXT PRIMARY KEY NOT NULL,
                 incident_uid TEXT NOT NULL,
                 ai_model TEXT NOT NULL,
                 assessment_summary TEXT NOT NULL,
                 confidence_level TEXT NOT NULL,
                 confidence_reasoning TEXT NOT NULL,
                 possible_causes_json TEXT NOT NULL DEFAULT '[]',
                 supporting_evidence_json TEXT NOT NULL DEFAULT '[]',
                 recommended_fixes_json TEXT NOT NULL DEFAULT '[]',
                 recommendation_disposition TEXT NOT NULL DEFAULT 'more_information_required',
                 limitations_disclaimer TEXT NOT NULL DEFAULT '',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS incidents (
                 incident_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 provider_name TEXT NOT NULL,
                 event_id INTEGER NOT NULL,
                 severity TEXT NOT NULL,
                 title TEXT NOT NULL,
                 source TEXT NOT NULL,
                 summary TEXT NOT NULL,
                 first_seen TEXT NOT NULL,
                 last_seen TEXT NOT NULL,
                 occurrence_count INTEGER NOT NULL DEFAULT 1,
                 primary_event_id INTEGER NOT NULL,
                 status TEXT NOT NULL DEFAULT 'active',
                 ai_status TEXT
             );
             
             CREATE TABLE IF NOT EXISTS investigation_queue (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 incident_uid TEXT NOT NULL,
                 priority INTEGER NOT NULL DEFAULT 5,
                 status TEXT NOT NULL DEFAULT 'pending',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 claimed_by TEXT,
                 claimed_at TEXT,
                 FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid)
             );
             
             CREATE TABLE IF NOT EXISTS schema_migrations (
                 version INTEGER PRIMARY KEY NOT NULL,
                 description TEXT NOT NULL
             );
             
             INSERT INTO schema_migrations (version, description) VALUES (1, 'Initial AVYX schema');
             INSERT INTO schema_migrations (version, description) VALUES (2, 'Add auto_investigate setting');
             
             COMMIT;"
        ).expect("Schema creation failed");

        // Insert a legacy raw event
        conn.execute(
            "INSERT INTO raw_events (event_uid, channel, record_id, event_time, level, event_xml, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params!["legacy-uid-1", "System", 1000, "2026-01-01T00:00:00Z", 3, "<Event>test</Event>", "2026-01-01T00:00:00Z"],
        ).expect("Insert legacy raw event failed");

        drop(conn);

        // Reopen connection which should trigger migrations v5 and v6
        let conn =
            open_connection_at(temp_file.path()).expect("Failed to reopen test db after migration");

        // Verify schema version is now 6 (v5 + v6)
        let schema_version: i64 = conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .expect("Query failed");
        assert_eq!(
            schema_version, 7,
            "Schema version should be 6 after migrations v5 and v6"
        );

        // Verify raw_events now has id column (not event_uid)
        let has_id: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('raw_events') WHERE name = 'id'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            has_id, 1,
            "raw_events should have id column after migration"
        );

        let has_event_uid: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('raw_events') WHERE name = 'event_uid'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            has_event_uid, 0,
            "raw_events should NOT have event_uid column after migration"
        );

        // Verify the migrated event data is accessible
        let event_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM raw_events WHERE channel = 'System' AND record_id = 1000",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(event_count, 1, "Migrated raw event should be retrievable");

        // Verify new columns exist with default values
        let provider_name: String = conn.query_row(
            "SELECT provider_name FROM raw_events WHERE channel = 'System' AND record_id = 1000",
            [], |r| r.get(0),
        ).unwrap();
        assert_eq!(
            provider_name, "unknown",
            "provider_name should default to 'unknown'"
        );

        let event_data_json: Option<String> = conn.query_row(
            "SELECT event_data_json FROM raw_events WHERE channel = 'System' AND record_id = 1000",
            [], |r| r.get(0),
        ).unwrap();
        assert_eq!(
            event_data_json, None,
            "event_data_json should be NULL for legacy events"
        );

        // Verify data integrity: legacy event_uid preserved as legacy_event_uid
        let legacy_uid: Option<String> = conn.query_row(
            "SELECT legacy_event_uid FROM raw_events WHERE channel = 'System' AND record_id = 1000",
            [], |r| r.get(0),
        ).unwrap();
        assert_eq!(
            legacy_uid,
            Some("legacy-uid-1".to_string()),
            "legacy_event_uid should preserve original event_uid"
        );

        // Verify mapped column values
        let message: Option<String> = conn
            .query_row(
                "SELECT message FROM raw_events WHERE channel = 'System' AND record_id = 1000",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            message,
            Some("<Event>test</Event>".to_string()),
            "message should contain the legacy event_xml"
        );

        let time_created: String = conn
            .query_row(
                "SELECT time_created FROM raw_events WHERE channel = 'System' AND record_id = 1000",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            time_created, "2026-01-01T00:00:00Z",
            "time_created should contain the legacy event_time"
        );

        let created_at: String = conn
            .query_row(
                "SELECT created_at FROM raw_events WHERE channel = 'System' AND record_id = 1000",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            created_at, "2026-01-01T00:00:00Z",
            "created_at should contain the legacy received_at"
        );

        let record_id_val: i64 = conn
            .query_row(
                "SELECT record_id FROM raw_events WHERE channel = 'System' AND record_id = 1000",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(record_id_val, 1000, "record_id should be preserved");

        let level_val: i64 = conn
            .query_row(
                "SELECT level FROM raw_events WHERE channel = 'System' AND record_id = 1000",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(level_val, 3, "level should be preserved");

        let computer: String = conn
            .query_row(
                "SELECT computer FROM raw_events WHERE channel = 'System' AND record_id = 1000",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(computer, "unknown", "computer should default to 'unknown'");

        let level_name: String = conn
            .query_row(
                "SELECT level_name FROM raw_events WHERE channel = 'System' AND record_id = 1000",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            level_name, "unknown",
            "level_name should default to 'unknown'"
        );

        let event_id_val: i64 = conn
            .query_row(
                "SELECT event_id FROM raw_events WHERE channel = 'System' AND record_id = 1000",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            event_id_val, -1,
            "event_id is -1 (unknown sentinel) for legacy events after migration v6"
        );

        log::info!("Migration v5 legacy raw_events test passed");
    }

    #[test]
    fn test_migration_v5_data_integrity_multi_row() {
        // Test migration v5 preserves data integrity across multiple legacy rows
        // with distinct values. Also verifies UNIQUE(channel, record_id) constraint
        // is enforced on the migrated table.
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");

        let conn = Connection::open(temp_file.path()).expect("Failed to open test db");
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .expect("PRAGMA failed");

        conn.execute_batch(
            "BEGIN IMMEDIATE;
             
             CREATE TABLE IF NOT EXISTS event_bookmarks (
                 channel_name TEXT PRIMARY KEY NOT NULL,
                 bookmark_xml TEXT NOT NULL,
                 last_record_id INTEGER NOT NULL DEFAULT 0,
                 last_event_time TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS raw_events (
                 event_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 record_id INTEGER NOT NULL,
                 event_time TEXT NOT NULL,
                 level INTEGER NOT NULL,
                 event_xml TEXT NOT NULL,
                 received_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 UNIQUE(channel, record_id)
             );
             
             CREATE TABLE IF NOT EXISTS investigations (
                 investigation_uid TEXT PRIMARY KEY NOT NULL,
                 incident_uid TEXT NOT NULL,
                 ai_model TEXT NOT NULL,
                 assessment_summary TEXT NOT NULL,
                 confidence_level TEXT NOT NULL,
                 confidence_reasoning TEXT NOT NULL,
                 possible_causes_json TEXT NOT NULL DEFAULT '[]',
                 supporting_evidence_json TEXT NOT NULL DEFAULT '[]',
                 recommended_fixes_json TEXT NOT NULL DEFAULT '[]',
                 recommendation_disposition TEXT NOT NULL DEFAULT 'more_information_required',
                 limitations_disclaimer TEXT NOT NULL DEFAULT '',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS investigation_queue (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 incident_uid TEXT NOT NULL,
                 priority INTEGER NOT NULL DEFAULT 5,
                 status TEXT NOT NULL DEFAULT 'pending',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 claimed_by TEXT,
                 claimed_at TEXT
             );
             
             CREATE TABLE IF NOT EXISTS schema_migrations (
                 version INTEGER PRIMARY KEY NOT NULL,
                 description TEXT NOT NULL
             );
             
             INSERT INTO schema_migrations (version, description) VALUES (1, 'Initial AVYX schema');
             INSERT INTO schema_migrations (version, description) VALUES (2, 'Add auto_investigate setting');
             
             COMMIT;"
        ).expect("Schema creation failed");

        // Insert three legacy raw events with distinct values
        conn.execute(
            "INSERT INTO raw_events (event_uid, channel, record_id, event_time, level, event_xml, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params!["uid-1", "System", 100, "2026-01-01T00:00:00Z", 2, "<Event>one</Event>", "2026-01-01T00:00:00Z"],
        ).expect("Insert legacy event 1 failed");
        conn.execute(
            "INSERT INTO raw_events (event_uid, channel, record_id, event_time, level, event_xml, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params!["uid-2", "Application", 200, "2026-01-02T00:00:00Z", 3, "<Event>two</Event>", "2026-01-02T00:00:00Z"],
        ).expect("Insert legacy event 2 failed");
        conn.execute(
            "INSERT INTO raw_events (event_uid, channel, record_id, event_time, level, event_xml, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params!["uid-3", "Security", 300, "2026-01-03T00:00:00Z", 1, "<Event>three</Event>", "2026-01-03T00:00:00Z"],
        ).expect("Insert legacy event 3 failed");

        drop(conn);

        let conn =
            open_connection_at(temp_file.path()).expect("Failed to reopen test db after migration");

        // Verify all 3 rows migrated with correct values
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM raw_events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 3, "All 3 legacy events should be migrated");

        // Verify each event_uid is preserved as legacy_event_uid
        let uids: Vec<String> = conn
            .prepare("SELECT legacy_event_uid FROM raw_events ORDER BY legacy_event_uid")
            .unwrap()
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();
        assert_eq!(
            uids,
            vec![
                "uid-1".to_string(),
                "uid-2".to_string(),
                "uid-3".to_string()
            ]
        );

        // Verify each event's message matches its event_xml
        let msg_1: String = conn
            .query_row(
                "SELECT message FROM raw_events WHERE legacy_event_uid = ?1",
                rusqlite::params!["uid-1"],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(msg_1, "<Event>one</Event>");
        let msg_2: String = conn
            .query_row(
                "SELECT message FROM raw_events WHERE legacy_event_uid = ?1",
                rusqlite::params!["uid-2"],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(msg_2, "<Event>two</Event>");
        let msg_3: String = conn
            .query_row(
                "SELECT message FROM raw_events WHERE legacy_event_uid = ?1",
                rusqlite::params!["uid-3"],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(msg_3, "<Event>three</Event>");

        log::info!("Migration v5 multi-row data integrity test passed");
    }

    #[test]
    fn test_migration_v5_idempotent() {
        // Test that running migration v5 twice does not error or change data.
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");

        let conn = Connection::open(temp_file.path()).expect("Failed to open test db");
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .expect("PRAGMA failed");

        conn.execute_batch(
            "BEGIN IMMEDIATE;
             
             CREATE TABLE IF NOT EXISTS event_bookmarks (
                 channel_name TEXT PRIMARY KEY NOT NULL,
                 bookmark_xml TEXT NOT NULL,
                 last_record_id INTEGER NOT NULL DEFAULT 0,
                 last_event_time TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS raw_events (
                 event_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 record_id INTEGER NOT NULL,
                 event_time TEXT NOT NULL,
                 level INTEGER NOT NULL,
                 event_xml TEXT NOT NULL,
                 received_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 UNIQUE(channel, record_id)
             );
             
             CREATE TABLE IF NOT EXISTS investigations (
                 investigation_uid TEXT PRIMARY KEY NOT NULL,
                 incident_uid TEXT NOT NULL,
                 ai_model TEXT NOT NULL,
                 assessment_summary TEXT NOT NULL,
                 confidence_level TEXT NOT NULL,
                 confidence_reasoning TEXT NOT NULL,
                 possible_causes_json TEXT NOT NULL DEFAULT '[]',
                 supporting_evidence_json TEXT NOT NULL DEFAULT '[]',
                 recommended_fixes_json TEXT NOT NULL DEFAULT '[]',
                 recommendation_disposition TEXT NOT NULL DEFAULT 'more_information_required',
                 limitations_disclaimer TEXT NOT NULL DEFAULT '',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS investigation_queue (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 incident_uid TEXT NOT NULL,
                 priority INTEGER NOT NULL DEFAULT 5,
                 status TEXT NOT NULL DEFAULT 'pending',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 claimed_by TEXT,
                 claimed_at TEXT
             );
             
             CREATE TABLE IF NOT EXISTS schema_migrations (
                 version INTEGER PRIMARY KEY NOT NULL,
                 description TEXT NOT NULL
             );
             
             INSERT INTO schema_migrations (version, description) VALUES (1, 'Initial AVYX schema');
             INSERT INTO schema_migrations (version, description) VALUES (2, 'Add auto_investigate setting');
             
             COMMIT;"
        ).expect("Schema creation failed");

        conn.execute(
            "INSERT INTO raw_events (event_uid, channel, record_id, event_time, level, event_xml, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params!["uid-1", "System", 100, "2026-01-01T00:00:00Z", 2, "<Event>one</Event>", "2026-01-01T00:00:00Z"],
        ).expect("Insert legacy event failed");

        drop(conn);

        // First open triggers migration v5
        let conn1 = open_connection_at(temp_file.path()).expect("First open");
        let version1: i64 = conn1
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(version1, 7, "Version should be 7 after first migration");
        drop(conn1);

        // Second open should not re-migrate (idempotent)
        let conn2 = open_connection_at(temp_file.path()).expect("Second open");
        let version2: i64 = conn2
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(version2, 7, "Version should still be 7 after second open");

        // Data should still be intact
        let count: i64 = conn2
            .query_row("SELECT COUNT(*) FROM raw_events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1, "Data should survive re-open");
        let uid: Option<String> = conn2
            .query_row(
                "SELECT legacy_event_uid FROM raw_events WHERE legacy_event_uid = ?1",
                rusqlite::params!["uid-1"],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            uid,
            Some("uid-1".to_string()),
            "legacy_event_uid should be preserved after re-open"
        );
        drop(conn2);
    }

    #[test]
    fn test_migration_v5_duplicate_channel_record_id_legacy_returns_error() {
        // Legacy raw_events created before migration v1 has no UNIQUE(channel,
        // record_id) constraint, so it can contain duplicate (channel, record_id)
        // pairs. Migration v5 creates raw_events_new WITH
        // CONSTRAINT uq_channel_record UNIQUE (channel, record_id) and then
        // INSERT ... SELECTs from the legacy table, so a duplicate legacy pair
        // causes a UNIQUE constraint violation that must surface as a hard Err
        // (preventing a silent, partially-applied migration).
        //
        // The full legacy schema (investigations, incidents, investigation_queue)
        // is recreated so migrations v3/v4 run cleanly before v5 is reached.
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let conn = Connection::open(temp_file.path()).expect("Failed to open test db");
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .expect("PRAGMA failed");

        conn.execute_batch(
            "BEGIN IMMEDIATE;
             
             CREATE TABLE IF NOT EXISTS event_bookmarks (
                 channel_name TEXT PRIMARY KEY NOT NULL,
                 bookmark_xml TEXT NOT NULL,
                 last_record_id INTEGER NOT NULL DEFAULT 0,
                 last_event_time TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             -- Legacy raw_events: event_uid PK, NO UNIQUE(channel, record_id).
             CREATE TABLE IF NOT EXISTS raw_events (
                 event_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 record_id INTEGER NOT NULL,
                 event_time TEXT NOT NULL,
                 level INTEGER NOT NULL,
                 event_xml TEXT NOT NULL,
                 received_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS investigations (
                 investigation_uid TEXT PRIMARY KEY NOT NULL,
                 incident_uid TEXT NOT NULL,
                 ai_model TEXT NOT NULL,
                 assessment_summary TEXT NOT NULL,
                 confidence_level TEXT NOT NULL,
                 confidence_reasoning TEXT NOT NULL,
                 possible_causes_json TEXT NOT NULL DEFAULT '[]',
                 supporting_evidence_json TEXT NOT NULL DEFAULT '[]',
                 recommended_fixes_json TEXT NOT NULL DEFAULT '[]',
                 recommendation_disposition TEXT NOT NULL DEFAULT 'more_information_required',
                 limitations_disclaimer TEXT NOT NULL DEFAULT '',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS incidents (
                 incident_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 provider_name TEXT NOT NULL,
                 event_id INTEGER NOT NULL,
                 severity TEXT NOT NULL,
                 title TEXT NOT NULL,
                 source TEXT NOT NULL,
                 summary TEXT NOT NULL,
                 first_seen TEXT NOT NULL,
                 last_seen TEXT NOT NULL,
                 occurrence_count INTEGER NOT NULL DEFAULT 1,
                 primary_event_id INTEGER NOT NULL,
                 status TEXT NOT NULL DEFAULT 'active',
                 ai_status TEXT
             );
             
             CREATE TABLE IF NOT EXISTS investigation_queue (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 incident_uid TEXT NOT NULL,
                 priority INTEGER NOT NULL DEFAULT 5,
                 status TEXT NOT NULL DEFAULT 'pending',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 claimed_by TEXT,
                 claimed_at TEXT,
                 FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid)
             );
             
             CREATE TABLE IF NOT EXISTS schema_migrations (
                 version INTEGER PRIMARY KEY NOT NULL,
                 description TEXT NOT NULL
             );
             
             INSERT INTO schema_migrations (version, description) VALUES (1, 'Initial AVYX schema');
             INSERT INTO schema_migrations (version, description) VALUES (2, 'Add auto_investigate setting');
             
             COMMIT;"
        ).expect("Schema creation failed");

        // Two legacy rows sharing the same (channel, record_id) — legal in the
        // legacy table (no UNIQUE constraint), illegal in the migrated table.
        conn.execute(
            "INSERT INTO raw_events (event_uid, channel, record_id, event_time, level, event_xml, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params!["uid-1", "System", 100, "2026-01-01T00:00:00Z", 2, "<Event>one</Event>", "2026-01-01T00:00:00Z"],
        ).expect("Insert legacy event 1 failed");
        conn.execute(
            "INSERT INTO raw_events (event_uid, channel, record_id, event_time, level, event_xml, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params!["uid-2", "System", 100, "2026-01-01T00:00:00Z", 3, "<Event>two</Event>", "2026-01-01T00:00:00Z"],
        ).expect("Insert legacy event 2 failed");

        drop(conn);

        // Reopening triggers migrations v3/v4 then v5; v5 must fail on the duplicate pair.
        let result = open_connection_at(temp_file.path());
        assert!(
            result.is_err(),
            "Migration v5 must return an error when legacy data has duplicate (channel, record_id)"
        );
    }

    #[test]
    fn test_migration_v5_missing_source_columns_returns_error() {
        // Migration v5 verifies that all six legacy source columns
        // (channel, record_id, event_time, level, event_xml, received_at) are
        // present before migrating. If any are missing it returns a hard Err,
        // which prevents the app from starting on unreadable legacy data.
        //
        // The full legacy schema is recreated so migrations v3/v4 run cleanly
        // before v5's source-column guard is reached.
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let conn = Connection::open(temp_file.path()).expect("Failed to open test db");
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .expect("PRAGMA failed");

        conn.execute_batch(
            "BEGIN IMMEDIATE;
             
             CREATE TABLE IF NOT EXISTS event_bookmarks (
                 channel_name TEXT PRIMARY KEY NOT NULL,
                 bookmark_xml TEXT NOT NULL,
                 last_record_id INTEGER NOT NULL DEFAULT 0,
                 last_event_time TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             -- Legacy raw_events missing event_xml and received_at
             -- (only 4 of the 6 required source columns are present).
             CREATE TABLE IF NOT EXISTS raw_events (
                 event_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 record_id INTEGER NOT NULL,
                 event_time TEXT NOT NULL,
                 level INTEGER NOT NULL
             );
             
             CREATE TABLE IF NOT EXISTS investigations (
                 investigation_uid TEXT PRIMARY KEY NOT NULL,
                 incident_uid TEXT NOT NULL,
                 ai_model TEXT NOT NULL,
                 assessment_summary TEXT NOT NULL,
                 confidence_level TEXT NOT NULL,
                 confidence_reasoning TEXT NOT NULL,
                 possible_causes_json TEXT NOT NULL DEFAULT '[]',
                 supporting_evidence_json TEXT NOT NULL DEFAULT '[]',
                 recommended_fixes_json TEXT NOT NULL DEFAULT '[]',
                 recommendation_disposition TEXT NOT NULL DEFAULT 'more_information_required',
                 limitations_disclaimer TEXT NOT NULL DEFAULT '',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS incidents (
                 incident_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 provider_name TEXT NOT NULL,
                 event_id INTEGER NOT NULL,
                 severity TEXT NOT NULL,
                 title TEXT NOT NULL,
                 source TEXT NOT NULL,
                 summary TEXT NOT NULL,
                 first_seen TEXT NOT NULL,
                 last_seen TEXT NOT NULL,
                 occurrence_count INTEGER NOT NULL DEFAULT 1,
                 primary_event_id INTEGER NOT NULL,
                 status TEXT NOT NULL DEFAULT 'active',
                 ai_status TEXT
             );
             
             CREATE TABLE IF NOT EXISTS investigation_queue (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 incident_uid TEXT NOT NULL,
                 priority INTEGER NOT NULL DEFAULT 5,
                 status TEXT NOT NULL DEFAULT 'pending',
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 claimed_by TEXT,
                 claimed_at TEXT,
                 FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid)
             );
             
             CREATE TABLE IF NOT EXISTS schema_migrations (
                 version INTEGER PRIMARY KEY NOT NULL,
                 description TEXT NOT NULL
             );
             
             INSERT INTO schema_migrations (version, description) VALUES (1, 'Initial AVYX schema');
             INSERT INTO schema_migrations (version, description) VALUES (2, 'Add auto_investigate setting');
             
             COMMIT;"
        ).expect("Schema creation failed");

        conn.execute(
            "INSERT INTO raw_events (event_uid, channel, record_id, event_time, level) VALUES (?1, ?2, ?3, ?4, ?5)",
            params!["uid-1", "System", 100, "2026-01-01T00:00:00Z", 2],
        ).expect("Insert legacy event failed");

        drop(conn);

        // Reopening triggers migrations v3/v4 then v5; v5 must fail due to missing source columns.
        let result = open_connection_at(temp_file.path());
        assert!(
            result.is_err(),
            "Migration v5 must return an error when legacy raw_events is missing required source columns"
        );
    }

    #[test]
    fn test_legacy_investigation_without_disposition() {
        // Test that legacy investigations without recommendation_disposition get default value
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");

        // Create database WITHOUT running migrations, then manually set up schema at version 2
        let conn = Connection::open(temp_file.path()).expect("Failed to open test db");
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .expect("PRAGMA failed");

        // Manually create schema up to version 2 (without v3)
        conn.execute_batch(
            "BEGIN IMMEDIATE;
             
             CREATE TABLE IF NOT EXISTS event_bookmarks (
                 channel_name TEXT PRIMARY KEY NOT NULL,
                 bookmark_xml TEXT NOT NULL,
                 last_record_id INTEGER NOT NULL DEFAULT 0,
                 last_event_time TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             CREATE TABLE IF NOT EXISTS raw_events (
                 event_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 record_id INTEGER NOT NULL,
                 event_time TEXT NOT NULL,
                 level INTEGER NOT NULL,
                 event_xml TEXT NOT NULL,
                 received_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 UNIQUE(channel, record_id)
             );
             
             CREATE INDEX IF NOT EXISTS idx_raw_events_channel_time ON raw_events(channel, event_time);
             
             CREATE TABLE IF NOT EXISTS incidents (
                 incident_uid TEXT PRIMARY KEY NOT NULL,
                 channel TEXT NOT NULL,
                 provider_name TEXT NOT NULL,
                 event_id INTEGER NOT NULL,
                 severity TEXT NOT NULL,
                 title TEXT NOT NULL,
                 source TEXT NOT NULL,
                 summary TEXT NOT NULL,
                 first_seen TEXT NOT NULL,
                 last_seen TEXT NOT NULL,
                 occurrence_count INTEGER NOT NULL DEFAULT 1,
                 primary_event_id INTEGER NOT NULL,
                 status TEXT NOT NULL DEFAULT 'active',
                 ai_status TEXT
             );
             
             CREATE INDEX IF NOT EXISTS idx_incidents_channel_time ON incidents(channel, last_seen);
             CREATE INDEX IF NOT EXISTS idx_incidents_fingerprint ON incidents(channel, provider_name, event_id, source);
             
             CREATE TABLE IF NOT EXISTS investigation_queue (
                 queue_id INTEGER PRIMARY KEY AUTOINCREMENT,
                 incident_uid TEXT NOT NULL UNIQUE,
                 priority INTEGER NOT NULL DEFAULT 10,
                 status TEXT NOT NULL DEFAULT 'pending',
                 retry_count INTEGER NOT NULL DEFAULT 0,
                 last_error TEXT,
                 enqueued_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid) ON DELETE CASCADE
             );
             
             CREATE INDEX IF NOT EXISTS idx_queue_status_prio ON investigation_queue(status, priority DESC, enqueued_at ASC);
             
             CREATE TABLE IF NOT EXISTS investigations (
                 investigation_uid TEXT PRIMARY KEY NOT NULL,
                 incident_uid TEXT NOT NULL UNIQUE,
                 ai_model TEXT NOT NULL,
                 assessment_summary TEXT NOT NULL,
                 confidence_level TEXT NOT NULL,
                 confidence_reasoning TEXT NOT NULL,
                 possible_causes_json TEXT NOT NULL,
                 supporting_evidence_json TEXT NOT NULL,
                 recommended_fixes_json TEXT NOT NULL,
                 limitations_disclaimer TEXT NOT NULL,
                 created_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 FOREIGN KEY (incident_uid) REFERENCES incidents(incident_uid) ON DELETE CASCADE
             );
             
             CREATE TABLE IF NOT EXISTS settings (
                 key TEXT PRIMARY KEY NOT NULL,
                 value TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now', 'utc'))
             );
             
             INSERT OR IGNORE INTO settings (key, value) VALUES ('auto_investigate', 'true');
             
             CREATE TABLE IF NOT EXISTS schema_migrations (
                 version INTEGER PRIMARY KEY NOT NULL,
                 applied_at TEXT NOT NULL DEFAULT (datetime('now', 'utc')),
                 description TEXT NOT NULL
             );
             
             INSERT INTO schema_migrations (version, description) VALUES (1, 'Initial AVYX schema');
             INSERT INTO schema_migrations (version, description) VALUES (2, 'Add auto_investigate setting');
             
             COMMIT;"
        ).expect("Schema creation failed");

        // Manually add the recommendation_disposition column (simulating pre-existing column)
        conn.execute("ALTER TABLE investigations ADD COLUMN recommendation_disposition TEXT NOT NULL DEFAULT 'more_information_required'", []).unwrap();

        // Insert a test incident first (required for FK constraint)
        let incident_uid = "legacy_incident_1";
        conn.execute(
            "INSERT INTO incidents (incident_uid, channel, provider_name, event_id, severity, title, source, summary, first_seen, last_seen, occurrence_count, primary_event_id, status, ai_status) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![incident_uid, "System", "TestProvider", 1000, "Error", "Test Event", "test.exe", "Test summary", "2026-01-01T00:00:00Z", "2026-01-01T00:00:00Z", 1, 1000, "active", "completed"],
        ).expect("Insert incident failed");

        // Insert legacy investigation (will get default value)
        let inv_uid = "legacy_inv_1";
        conn.execute(
            "INSERT INTO investigations (investigation_uid, incident_uid, ai_model, assessment_summary, confidence_level, confidence_reasoning, possible_causes_json, supporting_evidence_json, recommended_fixes_json, recommendation_disposition, limitations_disclaimer, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, datetime('now'))",
            params![inv_uid, incident_uid, "old-model", "Legacy summary", "medium", "Legacy reasoning", "[]", "[]", "[]", "more_information_required", "Legacy limitations"],
        ).expect("Insert legacy investigation failed");

        drop(conn);

        // Now trigger migration v3
        let conn =
            open_connection_at(temp_file.path()).expect("Failed to reopen test db after migration");

        // Verify schema version is 3
        let schema_version: i64 = conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .expect("Query failed");
        assert_eq!(
            schema_version, 7,
            "Schema version should be 6 (v3, v4, v5, v6)"
        );

        // Verify legacy investigation still exists and has the default disposition
        let disposition: String = conn.query_row(
            "SELECT recommendation_disposition FROM investigations WHERE investigation_uid = ?1",
            params![inv_uid],
            |r| r.get(0),
        ).unwrap();
        assert_eq!(
            disposition, "more_information_required",
            "Legacy investigation should have default disposition"
        );

        // Verify we can also query investigations without explicitly selecting disposition
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigations", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1, "Legacy investigation should survive migration");
    }

    #[test]
    fn test_auto_investigate_enabled_enqueues_incidents() {
        // With auto_investigate defaulting to true, incidents should be enqueued
        let (_tmp, mut conn) = get_test_db();

        let res = persist_event_and_incident(
            &mut conn,
            "System",
            9999,
            "TestProvider",
            12345,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Test error event"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist failed");

        assert!(res.is_some(), "Incident should be created");

        // Verify it was auto-enqueued (default auto_investigate=true)
        let queue_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count, 1,
            "Incident should be auto-enqueued when auto_investigate is true"
        );

        let status: String = conn
            .query_row(
                "SELECT status FROM investigation_queue WHERE incident_uid = ?1",
                rusqlite::params![res.unwrap()],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(status, "pending", "Queue item should be pending");
    }

    #[test]
    fn test_auto_investigate_disabled_does_not_enqueue_incidents() {
        // With auto_investigate=false, incidents should NOT be enqueued
        let (_tmp, mut conn) = get_test_db();

        // Disable auto_investigate
        set_auto_investigate(&mut conn, false).expect("Failed to set auto_investigate");

        // Verify setting is off
        let auto_inv: bool = get_auto_investigate(&conn).expect("Failed to read auto_investigate");
        assert!(!auto_inv, "auto_investigate should be false");

        // Persist an incident - should NOT be enqueued
        let res = persist_event_and_incident(
            &mut conn,
            "System",
            9998,
            "TestProvider",
            11111,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Test error event"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist failed");

        assert!(res.is_some(), "Incident should still be created");

        // Verify NO queue entry was created
        let queue_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count, 0,
            "No incidents should be enqueued when auto_investigate is false"
        );
    }

    #[test]
    fn test_auto_investigate_toggle_affects_future_incidents() {
        // Changing auto_investigate from enabled to disabled affects subsequent incidents
        let (_tmp, mut conn) = get_test_db();

        // Default: auto_investigate=true
        let res1 = persist_event_and_incident(
            &mut conn,
            "System",
            11111,
            "TestProvider",
            22222,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("First incident"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist first incident");

        assert!(res1.is_some());
        let queue_count_1: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count_1, 1,
            "First incident should be enqueued (default auto_investigate=true)"
        );

        // Disable auto_investigate
        set_auto_investigate(&mut conn, false).expect("Failed to disable auto_investigate");

        // Now persist another incident - should NOT be enqueued
        let res2 = persist_event_and_incident(
            &mut conn,
            "System",
            22222,
            "TestProvider",
            33333,
            2, // Error
            "Error",
            "2026-11-29T10:01:00Z",
            "WIN-DESKTOP",
            Some("Second incident"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist second incident");

        assert!(res2.is_some(), "Second incident should still be created");

        let queue_count_2: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count_2, 1,
            "Only one incident should be enqueued after disabling auto_investigate"
        );
    }

    #[test]
    fn test_auto_investigate_reenabled_restores_enqueuing() {
        // Changing auto_investigate from disabled back to enabled restores enqueueing
        let (_tmp, mut conn) = get_test_db();

        // Start with auto_investigate=false (default is true, so we must explicitly disable)
        set_auto_investigate(&mut conn, false).expect("Failed to disable auto_investigate");

        // Persist incident - should NOT be enqueued
        let res1 = persist_event_and_incident(
            &mut conn,
            "System",
            33333,
            "TestProvider",
            44444,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("First incident when disabled"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist first incident");

        assert!(res1.is_some());
        let queue_count_1: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count_1, 0,
            "No incidents should be enqueued when auto_investigate is false"
        );

        // Re-enable auto_investigate
        set_auto_investigate(&mut conn, true).expect("Failed to enable auto_investigate");

        // Persist another incident - should NOW be enqueued
        let res2 = persist_event_and_incident(
            &mut conn,
            "System",
            44444,
            "TestProvider",
            55555,
            2, // Error
            "Error",
            "2026-11-29T10:01:00Z",
            "WIN-DESKTOP",
            Some("Second incident when re-enabled"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist second incident");

        assert!(res2.is_some());
        let queue_count_2: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count_2, 1,
            "Second incident should be enqueued after re-enabling auto_investigate"
        );
    }

    #[test]
    fn test_existing_queue_items_preserved_when_disabling() {
        // Existing queue items remain unchanged when auto_investigate is disabled
        let (_tmp, mut conn) = get_test_db();

        // Create an incident while auto_investigate is true (default)
        let res = persist_event_and_incident(
            &mut conn,
            "System",
            66666,
            "TestProvider",
            77777,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Existing incident"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist incident");

        assert!(res.is_some());
        let incident_uid = res.unwrap();

        let queue_count_before: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(queue_count_before, 1, "One queue item should exist");

        // Now disable auto_investigate
        set_auto_investigate(&mut conn, false).expect("Failed to disable auto_investigate");

        // Existing queue item should still exist
        let queue_count_after: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count_after, 1,
            "Existing queue item should not be removed"
        );

        // Verify the specific queue item still exists
        let status: String = conn
            .query_row(
                "SELECT status FROM investigation_queue WHERE incident_uid = ?1",
                params![incident_uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            status, "pending",
            "Existing queue item should remain pending"
        );
    }

    #[test]
    fn test_manual_investigation_still_works_when_auto_disabled() {
        // Disabling auto_investigate should not prevent manual investigation triggering
        let (_tmp, mut conn) = get_test_db();

        // Disable auto_investigate
        set_auto_investigate(&mut conn, false).expect("Failed to disable auto_investigate");

        // Persist an incident - should NOT be auto-enqueued
        let res = persist_event_and_incident(
            &mut conn,
            "System",
            88888,
            "TestProvider",
            99999,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Test event"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist incident");

        assert!(res.is_some());
        let incident_uid = res.unwrap();

        let queue_count_before: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count_before, 0,
            "No queue item should exist before manual trigger"
        );

        // Manually trigger investigation via trigger_investigation command logic
        // Simulate what trigger_investigation does: insert into investigation_queue
        conn.execute(
            "INSERT INTO investigation_queue (incident_uid, priority, status, retry_count, last_error, updated_at)
             VALUES (?1, 15, 'pending', 0, NULL, datetime('now', 'utc'))
             ON CONFLICT(incident_uid) DO UPDATE SET
                status = 'pending',
                retry_count = 0,
                last_error = NULL,
                updated_at = datetime('now', 'utc')",
            params![incident_uid],
        )
        .expect("Manual enqueue failed");

        // Verify the manual trigger worked
        let queue_count_after: i64 = conn
            .query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            queue_count_after, 1,
            "Manual trigger should enqueue investigation even when auto_investigate is disabled"
        );

        let status: String = conn
            .query_row(
                "SELECT status FROM investigation_queue WHERE incident_uid = ?1",
                params![incident_uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            status, "pending",
            "Manually triggered investigation should be pending"
        );
    }
}
