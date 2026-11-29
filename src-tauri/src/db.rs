use std::fs;
use std::path::PathBuf;
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};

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
         PRAGMA busy_timeout = 5000;"
    )?;

    // Check integrity
    let check_result: String = conn.query_row("PRAGMA quick_check;", [], |row| row.get(0))?;
    if check_result != "ok" {
        log::warn!("Database integrity check failed: {}. Attempting recovery.", check_result);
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
         PRAGMA busy_timeout = 5000;"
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

             INSERT INTO schema_migrations (version, description) VALUES (1, 'Initial AVYX schema');

             COMMIT;"
        )?;
        log::info!("Applied initial database migration version 1");
    }

    Ok(())
}

pub fn get_bookmark(conn: &Connection, channel: &str) -> Result<Option<(i64, String)>> {
    let mut stmt = conn.prepare("SELECT last_record_id, bookmark_xml FROM event_bookmarks WHERE channel_name = ?1")?;
    let mut rows = stmt.query(params![channel])?;
    if let Some(row) = rows.next()? {
        Ok(Some((row.get(0)?, row.get(1)?)))
    } else {
        Ok(None)
    }
}

pub fn save_bookmark(conn: &Connection, channel: &str, record_id: i64, event_time: &str, bookmark_xml: &str) -> Result<()> {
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
        let is_synthetic = provider_name.to_lowercase().contains("test") || source.to_lowercase().contains("test");
        let title = if is_synthetic {
            format!("[Synthetic Test] {} (Event ID {})", provider_name, event_id)
        } else {
            format!("{} (Event ID {})", provider_name, event_id)
        };
        let summary = message.unwrap_or("No detailed message available").chars().take(200).collect::<String>();

        // Check if an open incident exists for this fingerprint (channel, provider_name, event_id, source)
        let mut check_stmt = tx.prepare(
            "SELECT incident_uid, occurrence_count FROM incidents
             WHERE channel = ?1 AND provider_name = ?2 AND event_id = ?3 AND source = ?4 AND status = 'open'
             LIMIT 1"
        )?;

        let existing: Option<(String, i64)> = check_stmt.query_row(
            params![channel, provider_name, event_id, source],
            |row| Ok((row.get(0)?, row.get(1)?))
        ).ok();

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
                let new_uid = format!("inc_{}_{}_{}_{}", channel.to_lowercase(), event_id, record_id, chrono::Utc::now().timestamp_millis());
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

                // Only Critical (1) and Error (2) automatically enqueue for AI investigation
                if level == 1 || level == 2 {
                    let priority = if level == 1 { 20 } else { 10 };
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
    let incident_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM incidents",
        [],
        |row| row.get(0),
    ).unwrap_or(0);

    let critical_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM incidents WHERE severity = 'critical'",
        [],
        |row| row.get(0),
    ).unwrap_or(0);

    let investigation_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM investigations",
        [],
        |row| row.get(0),
    ).unwrap_or(0);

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
         LIMIT ?1"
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

pub fn get_investigation_for_incident(conn: &Connection, incident_uid: &str) -> Result<Option<DbInvestigation>> {
    let mut stmt = conn.prepare(
        "SELECT investigation_uid, incident_uid, ai_model, assessment_summary,
                confidence_level, confidence_reasoning, possible_causes_json,
                supporting_evidence_json, recommended_fixes_json, limitations_disclaimer,
                created_at
         FROM investigations
         WHERE incident_uid = ?1
         LIMIT 1"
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
            limitations_disclaimer: row.get(9)?,
            created_at: row.get(10)?,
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

pub fn get_investigation_activities(conn: &Connection, limit: usize) -> Result<Vec<DbInvestigationActivity>> {
    let mut stmt = conn.prepare(
        "SELECT q.queue_id, q.incident_uid, i.title, q.status, q.last_error, q.updated_at
         FROM investigation_queue q
         JOIN incidents i ON q.incident_uid = i.incident_uid
         ORDER BY q.updated_at DESC
         LIMIT ?1"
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
         LIMIT 1"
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

pub fn get_queue_item_for_incident(conn: &Connection, incident_uid: &str) -> Result<Option<(String, Option<String>)>> {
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
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('schema_migrations', 'event_bookmarks', 'raw_events', 'incidents', 'investigation_queue', 'investigations')",
            [],
            |r| r.get(0),
        ).expect("Query failed");

        assert_eq!(table_count, 6, "All 6 required tables must exist");

        let schema_version: i64 = conn.query_row(
            "SELECT MAX(version) FROM schema_migrations",
            [],
            |r| r.get(0),
        ).expect("Query failed");

        assert_eq!(schema_version, 1, "Schema version must be 1");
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
        ).expect("Failed to persist event");

        assert!(res.is_some(), "Critical and Error events must create an incident");

        let raw_count: i64 = conn.query_row("SELECT COUNT(*) FROM raw_events", [], |r| r.get(0)).unwrap();
        assert_eq!(raw_count, 1);

        let incident_count: i64 = conn.query_row("SELECT COUNT(*) FROM incidents", [], |r| r.get(0)).unwrap();
        assert_eq!(incident_count, 1);

        let queue_count: i64 = conn.query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0)).unwrap();
        assert_eq!(queue_count, 1, "Error incidents must be enqueued for AI investigation");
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
        ).expect("First insert failed");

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
        ).expect("Replay should succeed without error");

        assert!(replay.is_none(), "Duplicate event replay must not create a duplicate incident");

        let raw_count: i64 = conn.query_row("SELECT COUNT(*) FROM raw_events", [], |r| r.get(0)).unwrap();
        assert_eq!(raw_count, 1, "Duplicate raw_events entry must not be created");
    }

    #[test]
    fn test_bookmark_persistence() {
        let (_tmp, mut conn) = get_test_db();

        let bm_xml = "<BookmarkList><Bookmark Channel='Application' RecordId='2002'/></BookmarkList>";
        persist_event_and_incident(
            &mut conn,
            "Application",
            2002,
            "TestSource",
            123,
            3, // Warning - recorded without creating an incident
            "Warning",
            "2026-11-29T10:05:00Z",
            "WIN-DESKTOP",
            Some("Disk space warning"),
            None,
            bm_xml,
        ).expect("Persist warning failed");

        let retrieved = get_bookmark(&conn, "Application").expect("Query failed");
        assert!(retrieved.is_some());
        let (record_id, saved_xml) = retrieved.unwrap();
        assert_eq!(record_id, 2002);
        assert_eq!(saved_xml, bm_xml);

        // Verify warning did not enqueue for AI investigation
        let queue_count: i64 = conn.query_row("SELECT COUNT(*) FROM investigation_queue", [], |r| r.get(0)).unwrap();
        assert_eq!(queue_count, 0, "Warning level events must not automatically enqueue for AI investigation");

        // Verify warning incident was created
        let incident_count: i64 = conn.query_row("SELECT COUNT(*) FROM incidents WHERE severity = 'warning'", [], |r| r.get(0)).unwrap();
        assert_eq!(incident_count, 1, "Warning incident is recorded for history");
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
        ).expect("Initial insert failed");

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

        assert!(tx_result.is_err(), "Transaction must fail on foreign key violation");

        // Verify rollback: raw event 101 must not exist, and bookmark must still be 100
        let (current_id, _) = get_bookmark(&conn, "System").unwrap().unwrap();
        assert_eq!(current_id, 100, "Bookmark must remain at 100 after rollback");

        let count: i64 = conn.query_row("SELECT COUNT(*) FROM raw_events WHERE record_id = 101", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 0, "Failed transaction writes must be rolled back completely");
    }
}
