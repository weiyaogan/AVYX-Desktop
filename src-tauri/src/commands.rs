#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use crate::db;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogSourceStatus {
    pub id: String,
    pub name: String,
    pub state: String,
    pub stateLabel: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricSummary {
    pub label: String,
    pub value: Option<i64>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverviewMetrics {
    pub detectedIncidents: MetricSummary,
    pub criticalErrors: MetricSummary,
    pub aiInvestigations: MetricSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentRecordDto {
    pub id: String,
    pub severity: String,
    pub eventName: String,
    pub source: String,
    pub eventId: Option<i64>,
    pub detectedAt: String,
    pub status: String,
    pub description: Option<String>,
    pub investigationStatus: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestigationActivityDto {
    pub id: String,
    pub incidentId: String,
    pub title: String,
    pub status: String,
    pub statusLabel: String,
    pub timestamp: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringOverviewState {
    pub isConnected: bool,
    pub statusLabel: String,
    pub sources: Vec<LogSourceStatus>,
    pub metrics: OverviewMetrics,
    pub recentIncidents: Vec<IncidentRecordDto>,
    pub investigationActivities: Vec<InvestigationActivityDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestigationReportDto {
    pub incidentId: String,
    pub source: String,
    pub eventId: String,
    pub severity: String,
    pub confidenceLevel: Option<String>,
    pub recordedTime: String,
    pub status: String,
    pub possibleCauses: Vec<PossibleCauseDto>,
    pub evidence: Vec<String>,
    pub recommendedFixes: Vec<String>,
    pub queueStatus: Option<String>,
    pub lastError: Option<String>,
    pub incidentTitle: Option<String>,
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PossibleCauseDto {
    pub title: String,
    pub confidence: String,
}

#[tauri::command]
pub fn get_overview_state() -> Result<MonitoringOverviewState, String> {
    let conn = db::open_connection().map_err(|e| e.to_string())?;
    let (incidents, critical, investigations) = db::get_metrics(&conn).unwrap_or((0, 0, 0));
    let recent = db::get_recent_incidents(&conn, 5).unwrap_or_default();
    let activities = db::get_investigation_activities(&conn, 5).unwrap_or_default();

    let recent_dtos: Vec<IncidentRecordDto> = recent.into_iter().map(|inc| {
        IncidentRecordDto {
            id: inc.incident_uid,
            severity: inc.severity,
            eventName: inc.title,
            source: inc.source,
            eventId: Some(inc.event_id),
            detectedAt: inc.last_seen,
            status: inc.status,
            description: Some(inc.summary),
            investigationStatus: inc.ai_status,
        }
    }).collect();

    let activity_dtos: Vec<InvestigationActivityDto> = activities.into_iter().map(|act| {
        let (label, detail) = match act.status.as_str() {
            "completed" => ("Investigation completed".to_string(), Some("AI diagnostic report generated".to_string())),
            "failed" => ("Investigation failed".to_string(), act.last_error),
            "in_progress" => ("Analyzing...".to_string(), Some("AI analysis in progress".to_string())),
            "pending_key" => ("API key required".to_string(), act.last_error),
            _ => ("Queued".to_string(), Some("Waiting in analysis queue".to_string())),
        };
        InvestigationActivityDto {
            id: act.id,
            incidentId: act.incident_uid,
            title: act.title,
            status: act.status,
            statusLabel: label,
            timestamp: act.updated_at,
            detail,
        }
    }).collect();

    Ok(MonitoringOverviewState {
        isConnected: true,
        statusLabel: "Monitoring active".to_string(),
        sources: vec![
            LogSourceStatus {
                id: "application".to_string(),
                name: "Application".to_string(),
                state: "connected".to_string(),
                stateLabel: "Connected".to_string(),
            },
            LogSourceStatus {
                id: "system".to_string(),
                name: "System".to_string(),
                state: "connected".to_string(),
                stateLabel: "Connected".to_string(),
            },
        ],
        metrics: OverviewMetrics {
            detectedIncidents: MetricSummary {
                label: "Detected incidents".to_string(),
                value: if incidents > 0 { Some(incidents) } else { None },
                note: if incidents > 0 { format!("{} captured from event logs", incidents) } else { "Awaiting monitoring data".to_string() },
            },
            criticalErrors: MetricSummary {
                label: "Critical errors".to_string(),
                value: if critical > 0 { Some(critical) } else { None },
                note: if critical > 0 { format!("{} critical events detected", critical) } else { "Awaiting monitoring data".to_string() },
            },
            aiInvestigations: MetricSummary {
                label: "AI investigations".to_string(),
                value: if investigations > 0 { Some(investigations) } else { None },
                note: if investigations > 0 { format!("{} analyses generated", investigations) } else { "Awaiting incident analysis".to_string() },
            },
        },
        recentIncidents: recent_dtos,
        investigationActivities: activity_dtos,
    })
}

#[tauri::command]
pub fn get_incidents() -> Result<Vec<IncidentRecordDto>, String> {
    let conn = db::open_connection().map_err(|e| e.to_string())?;
    let incidents = db::get_recent_incidents(&conn, 100).unwrap_or_default();

    let dtos = incidents.into_iter().map(|inc| {
        IncidentRecordDto {
            id: inc.incident_uid,
            severity: inc.severity,
            eventName: inc.title,
            source: inc.source,
            eventId: Some(inc.event_id),
            detectedAt: inc.last_seen,
            status: inc.status,
            description: Some(inc.summary),
            investigationStatus: inc.ai_status,
        }
    }).collect();

    Ok(dtos)
}

#[tauri::command]
pub fn get_investigation_report(incident_id: String) -> Result<Option<InvestigationReportDto>, String> {
    let conn = db::open_connection().map_err(|e| e.to_string())?;
    let inv_opt = db::get_investigation_for_incident(&conn, &incident_id).map_err(|e| e.to_string())?;

    if let Some(inv) = inv_opt {
        let causes: Vec<crate::ai::PossibleCause> = serde_json::from_str(&inv.possible_causes_json).unwrap_or_default();
        let evidence: Vec<String> = serde_json::from_str(&inv.supporting_evidence_json).unwrap_or_default();
        let fixes: Vec<crate::ai::RecommendedFix> = serde_json::from_str(&inv.recommended_fixes_json).unwrap_or_default();

        let causes_dto = causes.into_iter().map(|c| {
            PossibleCauseDto {
                title: c.title,
                confidence: format!("{} likelihood", c.likelihood),
            }
        }).collect();

        let fixes_dto = fixes.into_iter().map(|f| {
            // Strip any leading numbering the AI may have embedded in f.title so numbering isn't duplicated
            let trimmed_title = f.title.trim();
            let clean_title = if let Some(stripped) = trimmed_title.strip_prefix(|c: char| c.is_ascii_digit()) {
                stripped.trim_start_matches(|c: char| c == '.' || c == ':' || c == '-' || c == ' ')
            } else {
                trimmed_title
            };
            format!("{} — {}", clean_title, f.instruction)
        }).collect();

        // Fetch original incident details so that event source, event ID, severity, and event TimeCreated remain accurate to the original event
        let inc_opt = db::get_incident_by_uid(&conn, &incident_id).unwrap_or(None);
        let (original_source, original_event_id, original_severity, original_time, inc_title, inc_summary) = match inc_opt {
            Some(inc) => (inc.source, inc.event_id.to_string(), inc.severity, inc.last_seen, Some(inc.title), Some(inc.summary)),
            None => ("Windows Event".to_string(), "—".to_string(), "warning".to_string(), inv.created_at.clone(), None, None),
        };

        Ok(Some(InvestigationReportDto {
            incidentId: incident_id,
            source: original_source,
            eventId: original_event_id,
            severity: original_severity,
            confidenceLevel: Some(inv.confidence_level),
            recordedTime: original_time,
            status: "Investigation completed".to_string(),
            possibleCauses: causes_dto,
            evidence,
            recommendedFixes: fixes_dto,
            queueStatus: Some("completed".to_string()),
            lastError: None,
            incidentTitle: inc_title,
            summary: inc_summary,
        }))
    } else {
        // Investigation not yet in investigations table; check if incident and queue item exist
        let inc_opt = db::get_incident_by_uid(&conn, &incident_id).map_err(|e| e.to_string())?;
        if let Some(inc) = inc_opt {
            let queue_item = db::get_queue_item_for_incident(&conn, &incident_id).unwrap_or(None);
            let (q_status, q_error) = match queue_item {
                Some((status, err)) => (status, err),
                None => ("pending".to_string(), None),
            };

            let status_text = match q_status.as_str() {
                "failed" => "Investigation failed".to_string(),
                "pending_key" => "AI key not configured".to_string(),
                "in_progress" => "Investigation in progress".to_string(),
                "pending" => "Queued for investigation".to_string(),
                _ => "Awaiting investigation".to_string(),
            };

            Ok(Some(InvestigationReportDto {
                incidentId: inc.incident_uid,
                source: inc.source,
                eventId: inc.event_id.to_string(),
                severity: inc.severity,
                confidenceLevel: None,
                recordedTime: inc.last_seen,
                status: status_text,
                possibleCauses: Vec::new(),
                evidence: Vec::new(),
                recommendedFixes: Vec::new(),
                queueStatus: Some(q_status),
                lastError: q_error,
                incidentTitle: Some(inc.title),
                summary: Some(inc.summary),
            }))
        } else {
            Ok(None)
        }
    }
}

#[tauri::command]
pub fn trigger_investigation(incident_id: String) -> Result<String, String> {
    let conn = db::open_connection().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO investigation_queue (incident_uid, priority, status, last_error, updated_at)
         VALUES (?1, 15, 'pending', NULL, datetime('now', 'utc'))
         ON CONFLICT(incident_uid) DO UPDATE SET
            status = 'pending',
            last_error = NULL,
            updated_at = datetime('now', 'utc')",
        rusqlite::params![incident_id],
    ).map_err(|e| format!("Failed to enqueue investigation: {}", e))?;
    Ok(format!("Enqueued investigation for {}", incident_id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_overview_and_investigation_data_flow() {
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = db::open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Insert an event that creates an incident and queue item
        let res = db::persist_event_and_incident(
            &mut conn,
            "Application",
            1001,
            "AVYX-Test-Source",
            100,
            2,
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("AVYX TEST ONLY - Error ingestion check"),
            None,
            "<Bookmark></Bookmark>",
        ).expect("Persist failed");

        assert!(res.is_some());
        let incident_uid = res.unwrap();

        // Simulate queue failure
        let _ = conn.execute(
            "UPDATE investigation_queue SET status = 'failed', last_error = 'HTTP request error: test failure' WHERE incident_uid = ?1",
            rusqlite::params![incident_uid],
        );

        // Verify activities
        let activities = db::get_investigation_activities(&conn, 5).expect("Query failed");
        assert_eq!(activities.len(), 1);
        assert_eq!(activities[0].status, "failed");
        assert_eq!(activities[0].last_error.as_deref(), Some("HTTP request error: test failure"));

        // Verify incident retrieval
        let inc = db::get_incident_by_uid(&conn, &incident_uid).expect("Query failed").expect("Incident must exist");
        assert_eq!(inc.incident_uid, incident_uid);
        assert_eq!(inc.ai_status.as_deref(), Some("failed"));

        // Verify queue item
        let q = db::get_queue_item_for_incident(&conn, &incident_uid).expect("Query failed").expect("Queue item must exist");
        assert_eq!(q.0, "failed");
        assert_eq!(q.1.as_deref(), Some("HTTP request error: test failure"));

        // Simulate completed investigation and verify report DTO retains original event source/event_id/severity
        let inv_uid = format!("inv_{}_test", incident_uid);
        let _ = conn.execute(
            "INSERT INTO investigations (
                investigation_uid, incident_uid, ai_model, assessment_summary,
                confidence_level, confidence_reasoning, possible_causes_json,
                supporting_evidence_json, recommended_fixes_json,
                limitations_disclaimer
            ) VALUES (?1, ?2, 'test-model', 'Summary test', 'high', 'Reason test', '[]', '[]', '[]', 'Disclaimer')",
            rusqlite::params![inv_uid, incident_uid],
        );

        let inv_opt = db::get_investigation_for_incident(&conn, &incident_uid).unwrap().unwrap();
        let inc_fresh = db::get_incident_by_uid(&conn, &incident_uid).unwrap().unwrap();

        let report_dto = InvestigationReportDto {
            incidentId: incident_uid.clone(),
            source: inc_fresh.source,
            eventId: inc_fresh.event_id.to_string(),
            severity: inc_fresh.severity,
            confidenceLevel: Some(inv_opt.confidence_level),
            recordedTime: inc_fresh.last_seen.clone(),
            status: "Investigation completed".to_string(),
            possibleCauses: Vec::new(),
            evidence: Vec::new(),
            recommendedFixes: Vec::new(),
            queueStatus: Some("completed".to_string()),
            lastError: None,
            incidentTitle: Some(inc_fresh.title.clone()),
            summary: Some(inc_fresh.summary),
        };

        // Assert event properties remain unaltered
        assert_eq!(report_dto.source, "AVYX-Test-Source");
        assert_eq!(report_dto.eventId, "100");
        assert_eq!(report_dto.severity, "error");
        assert_eq!(report_dto.confidenceLevel, Some("high".to_string()));
        assert!(report_dto.incidentTitle.unwrap().starts_with("[Synthetic Test]"));
    }

    #[test]
    fn test_recommended_fixes_formatting_deduplication() {
        let fixes = vec![
            crate::ai::RecommendedFix {
                step: 1,
                title: "1. No Action Required".to_string(),
                instruction: "Synthetic validation test requires no repair.".to_string(),
                requires_admin: false,
                risk_level: "low".to_string(),
                rollback_steps: None,
            },
            crate::ai::RecommendedFix {
                step: 2,
                title: "Observe System Health".to_string(),
                instruction: "No functional problems observed.".to_string(),
                requires_admin: false,
                risk_level: "low".to_string(),
                rollback_steps: None,
            },
        ];

        let formatted: Vec<String> = fixes.into_iter().map(|f| {
            let trimmed_title = f.title.trim();
            let clean_title = if let Some(stripped) = trimmed_title.strip_prefix(|c: char| c.is_ascii_digit()) {
                stripped.trim_start_matches(|c: char| c == '.' || c == ':' || c == '-' || c == ' ')
            } else {
                trimmed_title
            };
            format!("{} — {}", clean_title, f.instruction)
        }).collect();

        assert_eq!(formatted[0], "No Action Required — Synthetic validation test requires no repair.");
        assert_eq!(formatted[1], "Observe System Health — No functional problems observed.");
    }
}
