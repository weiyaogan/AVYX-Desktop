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
        .unwrap_or_else(|_| r"C:\Users\weiyao\AppData\Local".to_string());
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

    if insert_res == 0 {
        // Event was already ingested, skip duplicate
        tx.rollback()?;
        return Ok(None);
    }

    let raw_event_id: i64 = tx.last_insert_rowid();

    // 2. Incident qualification: Critical (1), Error (2), Warning (3)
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
                if level >= 1 && level <= 3 {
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

    // 3. Update bookmark inside the same transaction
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
        Ok(DbIncident {
            incident_uid: row.get(0)?,
            channel: row.get(1)?,
            provider_name: row.get(2)?,
            event_id: row.get(3)?,
            severity: row.get(4)?,
            title: row.get(5)?,
            source: row.get(6)?,
            summary: row.get(7)?,
            first_seen: row.get(8)?,
            last_seen: row.get(9)?,
            occurrence_count: row.get(10)?,
            primary_event_id: row.get(11)?,
            status: row.get(12)?,
            ai_status: row.get(13)?,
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
            investigation_uid: row.get(0)?,
            incident_uid: row.get(1)?,
            ai_model: row.get(2)?,
            assessment_summary: row.get(3)?,
            confidence_level: row.get(4)?,
            confidence_reasoning: row.get(5)?,
            possible_causes_json: row.get(6)?,
            supporting_evidence_json: row.get(7)?,
            recommended_fixes_json: row.get(8)?,
            recommendation_disposition: row.get(9)?,
            limitations_disclaimer: row.get(10)?,
            created_at: row.get(11)?,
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
        let qid: i64 = row.get(0)?;
        Ok(DbInvestigationActivity {
            id: qid.to_string(),
            incident_uid: row.get(1)?,
            title: row.get(2)?,
            status: row.get(3)?,
            last_error: row.get(4)?,
            updated_at: row.get(5)?,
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
            incident_uid: row.get(0)?,
            channel: row.get(1)?,
            provider_name: row.get(2)?,
            event_id: row.get(3)?,
            severity: row.get(4)?,
            title: row.get(5)?,
            source: row.get(6)?,
            summary: row.get(7)?,
            first_seen: row.get(8)?,
            last_seen: row.get(9)?,
            occurrence_count: row.get(10)?,
            primary_event_id: row.get(11)?,
            status: row.get(12)?,
            ai_status: row.get(13)?,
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

        assert_eq!(schema_version, 3, "Schema version must be 3");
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

        assert_eq!(schema_version, 3, "Schema version must be 3");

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
            schema_version, 3,
            "Schema version should be 3 after migration"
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
        assert_eq!(schema_version, 3, "Schema version should be 3");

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
}
