#[cfg(test)]
use rusqlite::params;
#[cfg(test)]
use tempfile::NamedTempFile;

#[test]
fn test_queue_recovery_in_progress_with_existing_investigation() {
    let temp_file = NamedTempFile::new().expect("Failed to create temp file");
    let mut conn = crate::db::open_connection_at(temp_file.path()).expect("Failed to open test db");

    // Insert a raw event first (incidents.primary_event_id references raw_events.id)
    let _ = conn.execute(
        "INSERT INTO raw_events (channel, record_id, provider_name, event_id, level, level_name,
             time_created, computer, message, event_data_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        rusqlite::params![
            "System", 1001, "TestProvider", 1001, 2, "Warning",
            "2026-11-29T10:00:00Z", "WIN-DESKTOP",
            "Test Event", "{}"
        ],
    ).unwrap();
    let event_id: i64 = conn
        .query_row("SELECT last_insert_rowid()", [], |r| r.get(0))
        .unwrap();

    let incident_uid = "inc_test_1";
    let _ = conn
        .execute(
            "INSERT INTO incidents (incident_uid, channel, provider_name, event_id, severity,
             title, source, summary, first_seen, last_seen, occurrence_count,
             primary_event_id, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            rusqlite::params![
                incident_uid,
                "System",
                "TestProvider",
                1001,
                "warning",
                "Test Event",
                "TestSource",
                "Test summary",
                "2026-11-29T10:00:00Z",
                "2026-11-29T10:00:00Z",
                1,
                event_id,
                "open"
            ],
        )
        .unwrap();

    // Insert an existing investigation (simulating completed investigation before crash)
    let _ = conn.execute(
        "INSERT INTO investigations (investigation_uid, incident_uid, ai_model, assessment_summary,
             confidence_level, confidence_reasoning, possible_causes_json,
             supporting_evidence_json, recommended_fixes_json,
             recommendation_disposition, limitations_disclaimer)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        rusqlite::params![
            "inv_test_1", incident_uid, "test-model", "Test summary",
            "high", "Test reasoning", "[]", "[]", "[]", "action_required",
            "Test limitations",
        ],
    ).unwrap();

    conn.execute(
        "INSERT INTO investigation_queue (incident_uid, priority, status, retry_count, last_error, updated_at)
         VALUES (?1, 15, 'in_progress', 0, NULL, datetime('now', 'utc'))",
        params![incident_uid],
    ).unwrap();

    let mut stmt = conn
        .prepare("SELECT queue_id FROM investigation_queue WHERE status = 'in_progress'")
        .unwrap();
    let mut rows = stmt.query([]).unwrap();
    let mut queue_ids: Vec<i64> = Vec::new();
    while let Ok(Some(row)) = rows.next() {
        queue_ids.push(row.get(0).unwrap());
    }

    for queue_id in &queue_ids {
        let existing = crate::db::get_investigation_for_incident(&conn, incident_uid);
        if existing.is_ok() && existing.unwrap().is_some() {
            conn.execute(
                "UPDATE investigation_queue SET status = 'completed', last_error = NULL, updated_at = datetime('now', 'utc') WHERE queue_id = ?1",
                params![queue_id],
            ).unwrap();
        }
    }

    let status: String = conn
        .query_row(
            "SELECT status FROM investigation_queue WHERE queue_id = ?1",
            params![queue_ids[0]],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, "completed");
}

#[test]
fn test_queue_recovery_in_progress_without_investigation() {
    let temp_file = NamedTempFile::new().expect("Failed to create temp file");
    let mut conn = crate::db::open_connection_at(temp_file.path()).expect("Failed to open test db");

    // Insert a raw event first (incidents.primary_event_id references raw_events.id)
    let _ = conn.execute(
        "INSERT INTO raw_events (channel, record_id, provider_name, event_id, level, level_name,
             time_created, computer, message, event_data_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        rusqlite::params![
            "System", 1001, "TestProvider", 1001, 2, "Warning",
            "2026-11-29T10:00:00Z", "WIN-DESKTOP",
            "Test Event", "{}"
        ],
    ).unwrap();
    let event_id: i64 = conn
        .query_row("SELECT last_insert_rowid()", [], |r| r.get(0))
        .unwrap();

    let incident_uid = "inc_test_1";
    let _ = conn
        .execute(
            "INSERT INTO incidents (incident_uid, channel, provider_name, event_id, severity,
             title, source, summary, first_seen, last_seen, occurrence_count,
             primary_event_id, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            rusqlite::params![
                incident_uid,
                "System",
                "TestProvider",
                1001,
                "warning",
                "Test Event",
                "TestSource",
                "Test summary",
                "2026-11-29T10:00:00Z",
                "2026-11-29T10:00:00Z",
                1,
                event_id,
                "open"
            ],
        )
        .unwrap();

    conn.execute(
        "INSERT INTO investigation_queue (incident_uid, priority, status, retry_count, last_error, updated_at)
         VALUES (?1, 15, 'in_progress', 0, NULL, datetime('now', 'utc'))",
        params![incident_uid],
    ).unwrap();

    let mut stmt = conn
        .prepare("SELECT queue_id FROM investigation_queue WHERE status = 'in_progress'")
        .unwrap();
    let mut rows = stmt.query([]).unwrap();
    let mut queue_ids: Vec<i64> = Vec::new();
    while let Ok(Some(row)) = rows.next() {
        queue_ids.push(row.get(0).unwrap());
    }

    for queue_id in &queue_ids {
        let existing = crate::db::get_investigation_for_incident(&conn, incident_uid);
        if existing.is_ok() && existing.unwrap().is_some() {
            conn.execute(
                "UPDATE investigation_queue SET status = 'completed', last_error = NULL, updated_at = datetime('now', 'utc') WHERE queue_id = ?1",
                params![queue_id],
            ).unwrap();
        } else {
            conn.execute(
                "UPDATE investigation_queue SET status = 'pending', updated_at = datetime('now', 'utc') WHERE queue_id = ?1",
                params![queue_id],
            ).unwrap();
        }
    }

    let status: String = conn
        .query_row(
            "SELECT status FROM investigation_queue WHERE queue_id = ?1",
            params![queue_ids[0]],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, "pending");
}
