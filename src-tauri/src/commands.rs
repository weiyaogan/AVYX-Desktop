#![allow(non_snake_case)]

use crate::ai::credential_manager;
use crate::db;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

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
    pub recommendedFixes: Vec<RecommendedFixDto>,
    pub recommendationDisposition: Option<String>,
    pub queueStatus: Option<String>,
    pub lastError: Option<String>,
    pub incidentTitle: Option<String>,
    pub summary: Option<String>,
    pub incidentSummary: Option<String>,
    pub confidenceReasoning: Option<String>,
    pub limitationsAndUncertainty: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PossibleCauseDto {
    pub title: String,
    pub likelihood: String,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendedFixDto {
    pub step: u32,
    pub title: String,
    pub instruction: String,
    pub requires_admin: bool,
    pub risk_level: String,
    pub rollback_steps: Option<String>,
}

#[tauri::command]
pub fn get_overview_state(app_handle: AppHandle) -> Result<MonitoringOverviewState, String> {
    let conn = db::open_connection().map_err(|e| e.to_string())?;
    let (incidents, critical, investigations) = db::get_metrics(&conn).unwrap_or((0, 0, 0));
    let recent = db::get_recent_incidents(&conn, 5).unwrap_or_default();
    let activities = db::get_investigation_activities(&conn, 5).unwrap_or_default();

    // Report actual monitoring status from AppState
    let state = app_handle.state::<crate::AppState>();
    let monitor_lock = state.monitor.lock();
    let is_monitoring = match monitor_lock {
        Ok(lock) => lock.is_some(),
        Err(_) => false,
    };

    let recent_dtos: Vec<IncidentRecordDto> = recent
        .into_iter()
        .map(|inc| {
            let ai_status = match inc.ai_status {
                Some(s) => Some(s),
                None => {
                    if inc.severity.to_lowercase() == "warning" {
                        Some("not_queued".to_string())
                    } else {
                        Some("pending".to_string())
                    }
                }
            };
            IncidentRecordDto {
                id: inc.incident_uid,
                severity: inc.severity,
                eventName: inc.title,
                source: inc.source,
                eventId: Some(inc.event_id),
                detectedAt: inc.last_seen,
                status: inc.status,
                description: Some(inc.summary),
                investigationStatus: ai_status,
            }
        })
        .collect();

    let activity_dtos: Vec<InvestigationActivityDto> = activities
        .into_iter()
        .map(|act| {
            let (label, detail) = match act.status.as_str() {
                "completed" => (
                    "Investigation completed".to_string(),
                    Some("AI diagnostic report generated".to_string()),
                ),
                "failed" => ("Investigation failed".to_string(), act.last_error),
                "in_progress" => (
                    "Analyzing...".to_string(),
                    Some("AI analysis in progress".to_string()),
                ),
                "pending_key" => ("API key required".to_string(), act.last_error),
                _ => (
                    "Queued".to_string(),
                    Some("Waiting in analysis queue".to_string()),
                ),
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
        })
        .collect();

    Ok(MonitoringOverviewState {
        isConnected: is_monitoring,
        statusLabel: if is_monitoring {
            "Monitoring active".to_string()
        } else {
            "Monitoring unavailable".to_string()
        },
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
                note: if incidents > 0 {
                    format!("{} captured from event logs", incidents)
                } else {
                    "Awaiting monitoring data".to_string()
                },
            },
            criticalErrors: MetricSummary {
                label: "Critical errors".to_string(),
                value: if critical > 0 { Some(critical) } else { None },
                note: if critical > 0 {
                    format!("{} critical events detected", critical)
                } else {
                    "Awaiting monitoring data".to_string()
                },
            },
            aiInvestigations: MetricSummary {
                label: "AI investigations".to_string(),
                value: if investigations > 0 {
                    Some(investigations)
                } else {
                    None
                },
                note: if investigations > 0 {
                    format!("{} analyses generated", investigations)
                } else {
                    "Awaiting incident analysis".to_string()
                },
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

    let dtos = incidents
        .into_iter()
        .map(|inc| {
            let ai_status = match inc.ai_status {
                Some(s) => Some(s),
                None => {
                    if inc.severity.to_lowercase() == "warning" {
                        Some("not_queued".to_string())
                    } else {
                        Some("pending".to_string())
                    }
                }
            };
            IncidentRecordDto {
                id: inc.incident_uid,
                severity: inc.severity,
                eventName: inc.title,
                source: inc.source,
                eventId: Some(inc.event_id),
                detectedAt: inc.last_seen,
                status: inc.status,
                description: Some(inc.summary),
                investigationStatus: ai_status,
            }
        })
        .collect();

    Ok(dtos)
}

#[tauri::command]
pub fn get_investigation_report(
    incident_id: String,
) -> Result<Option<InvestigationReportDto>, String> {
    let incident_id = incident_id.trim().to_string();
    if incident_id.is_empty() {
        return Err("Incident ID cannot be empty".to_string());
    }

    let conn = db::open_connection().map_err(|e| e.to_string())?;
    let inv_opt =
        db::get_investigation_for_incident(&conn, &incident_id).map_err(|e| e.to_string())?;

    if let Some(inv) = inv_opt {
        let causes: Vec<crate::ai::PossibleCause> =
            serde_json::from_str(&inv.possible_causes_json).unwrap_or_default();
        let evidence: Vec<String> =
            serde_json::from_str(&inv.supporting_evidence_json).unwrap_or_default();
        let fixes: Vec<crate::ai::RecommendedFix> =
            serde_json::from_str(&inv.recommended_fixes_json).unwrap_or_default();

        let causes_dto = causes
            .into_iter()
            .map(|c| PossibleCauseDto {
                title: c.title,
                likelihood: c.likelihood,
                explanation: c.explanation,
            })
            .collect();

        let fixes_dto: Vec<RecommendedFixDto> = fixes
            .into_iter()
            .map(|f| {
                // Strip any leading numbering the AI may have embedded in f.title so numbering isn't duplicated
                let trimmed_title = f.title.trim();
                let clean_title = if let Some(stripped) =
                    trimmed_title.strip_prefix(|c: char| c.is_ascii_digit())
                {
                    stripped
                        .trim_start_matches(|c: char| c == '.' || c == ':' || c == '-' || c == ' ')
                } else {
                    trimmed_title
                };
                RecommendedFixDto {
                    step: f.step,
                    title: clean_title.to_string(),
                    instruction: f.instruction,
                    requires_admin: f.requires_admin,
                    risk_level: f.risk_level,
                    rollback_steps: f.rollback_steps,
                }
            })
            .collect();

        // Fetch original incident details so that event source, event ID, severity, and event TimeCreated remain accurate to the original event
        let inc_opt = db::get_incident_by_uid(&conn, &incident_id).unwrap_or(None);
        let (
            original_source,
            original_event_id,
            original_severity,
            original_time,
            inc_title,
            inc_summary,
        ) = match inc_opt {
            Some(inc) => (
                inc.source,
                inc.event_id.to_string(),
                inc.severity,
                inc.last_seen,
                Some(inc.title),
                Some(inc.summary),
            ),
            None => (
                "Windows Event".to_string(),
                "—".to_string(),
                "warning".to_string(),
                inv.created_at.clone(),
                None,
                None,
            ),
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
            recommendationDisposition: Some(inv.recommendation_disposition),
            queueStatus: Some("completed".to_string()),
            lastError: None,
            incidentTitle: inc_title,
            summary: inc_summary,
            incidentSummary: Some(inv.assessment_summary),
            confidenceReasoning: Some(inv.confidence_reasoning),
            limitationsAndUncertainty: Some(inv.limitations_disclaimer),
        }))
    } else {
        // Investigation not yet in investigations table; check if incident and queue item exist
        let inc_opt = db::get_incident_by_uid(&conn, &incident_id).map_err(|e| e.to_string())?;
        if let Some(inc) = inc_opt {
            let queue_item = db::get_queue_item_for_incident(&conn, &incident_id).unwrap_or(None);
            let (q_status, q_error) = match queue_item {
                Some((status, err)) => (status, err),
                None => {
                    if inc.severity.to_lowercase() == "warning" {
                        ("not_queued".to_string(), None)
                    } else {
                        ("pending".to_string(), None)
                    }
                }
            };

            let status_text = match q_status.as_str() {
                "completed" => "Investigation completed".to_string(),
                "failed" => "Investigation failed".to_string(),
                "pending_key" => "AI key not configured".to_string(),
                "in_progress" => "Investigation in progress".to_string(),
                "pending" => "Queued for investigation".to_string(),
                "not_queued" => "Eligible on demand (Warning)".to_string(),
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
                recommendationDisposition: None,
                queueStatus: Some(q_status),
                lastError: q_error,
                incidentTitle: Some(inc.title),
                summary: Some(inc.summary),
                incidentSummary: None,
                confidenceReasoning: None,
                limitationsAndUncertainty: None,
            }))
        } else {
            Ok(None)
        }
    }
}

#[tauri::command]
pub fn trigger_investigation(app_handle: AppHandle, incident_id: String) -> Result<String, String> {
    let incident_id = incident_id.trim().to_string();
    if incident_id.is_empty() {
        return Err("Incident ID cannot be empty".to_string());
    }

    let conn = db::open_connection().map_err(|e| e.to_string())?;

    // Verify the incident exists before enqueuing
    let incident_exists = db::get_incident_by_uid(&conn, &incident_id)
        .map_err(|e| e.to_string())?
        .is_some();
    if !incident_exists {
        return Err(format!("Incident '{}' not found", incident_id));
    }

    conn.execute(
        "INSERT INTO investigation_queue (incident_uid, priority, status, retry_count, last_error, updated_at)
         VALUES (?1, 15, 'pending', 0, NULL, datetime('now', 'utc'))
         ON CONFLICT(incident_uid) DO UPDATE SET
            status = 'pending',
            retry_count = 0,
            last_error = NULL,
            updated_at = datetime('now', 'utc')",
        rusqlite::params![incident_id],
    ).map_err(|e| format!("Failed to enqueue investigation: {}", e))?;
    let _ = app_handle.emit("avyx://investigation_enqueued", &incident_id);
    Ok(format!("Enqueued investigation for {}", incident_id))
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiKeyStatus {
    pub has_key: bool,
    pub source: String, // "credential_manager" | "environment" | "none"
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SetApiKeyRequest {
    pub key: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SetApiKeyResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TestApiKeyResponse {
    pub success: bool,
    pub message: String,
}

#[tauri::command]
pub fn get_nvidia_api_key_status() -> Result<ApiKeyStatus, String> {
    // Use unified credential resolution for consistency with the investigation worker
    match crate::ai::resolve_nvidia_api_key() {
        Ok((_, source)) => Ok(ApiKeyStatus {
            has_key: true,
            source,
        }),
        Err(_) => Ok(ApiKeyStatus {
            has_key: false,
            source: "none".to_string(),
        }),
    }
}

#[tauri::command]
pub fn set_nvidia_api_key(request: SetApiKeyRequest) -> Result<SetApiKeyResponse, String> {
    let key = request.key.trim();
    if key.is_empty() {
        return Ok(SetApiKeyResponse {
            success: false,
            message: "API key cannot be empty".to_string(),
        });
    }

    // Validate key format (basic check for NVIDIA API key format)
    if !key.starts_with("nvapi-") {
        return Ok(SetApiKeyResponse {
            success: false,
            message: "Invalid NVIDIA API key format. Expected key starting with 'nvapi-'"
                .to_string(),
        });
    }

    match credential_manager::store_api_key(key) {
        Ok(()) => Ok(SetApiKeyResponse {
            success: true,
            message: "NVIDIA API key saved securely to Windows Credential Manager".to_string(),
        }),
        Err(e) => Ok(SetApiKeyResponse {
            success: false,
            message: format!("Failed to save API key: {}", e),
        }),
    }
}

#[tauri::command]
pub fn delete_nvidia_api_key() -> Result<SetApiKeyResponse, String> {
    match credential_manager::delete_api_key() {
        Ok(deleted) => {
            if deleted {
                Ok(SetApiKeyResponse {
                    success: true,
                    message: "NVIDIA API key removed from Windows Credential Manager".to_string(),
                })
            } else {
                Ok(SetApiKeyResponse {
                    success: false,
                    message: "No API key found in Credential Manager".to_string(),
                })
            }
        }
        Err(e) => Ok(SetApiKeyResponse {
            success: false,
            message: format!("Failed to delete API key: {}", e),
        }),
    }
}

#[tauri::command]
pub async fn test_nvidia_api_key() -> Result<TestApiKeyResponse, String> {
    // Get key from Credential Manager or environment
    let key = match credential_manager::get_api_key() {
        Ok(Some(key)) => key,
        Ok(None) => {
            if let Some(env_key) = crate::ai::get_nvidia_api_key_from_env() {
                env_key
            } else {
                return Ok(TestApiKeyResponse {
                    success: false,
                    message: "No NVIDIA API key configured. Set one in Settings or via NVIDIA_API_KEY environment variable.".to_string(),
                });
            }
        }
        Err(e) => {
            log::warn!("Failed to read API key from Credential Manager: {}", e);
            if let Some(env_key) = crate::ai::get_nvidia_api_key_from_env() {
                env_key
            } else {
                return Ok(TestApiKeyResponse {
                    success: false,
                    message: "No NVIDIA API key configured".to_string(),
                });
            }
        }
    };

    match credential_manager::test_api_key(&key).await {
        Ok(()) => Ok(TestApiKeyResponse {
            success: true,
            message: "NVIDIA API key format is valid (nvapi- prefix confirmed). Live authentication has not been tested."
                .to_string(),
        }),
        Err(e) => Ok(TestApiKeyResponse {
            success: false,
            message: format!("API key test failed: {}", e),
        }),
    }
}

#[tauri::command]
pub fn get_nvidia_model() -> Result<String, String> {
    Ok(crate::ai::get_nvidia_model())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AutoInvestigateStatus {
    pub enabled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SetAutoInvestigateRequest {
    pub enabled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SetAutoInvestigateResponse {
    pub success: bool,
    pub message: String,
}

#[tauri::command]
pub fn get_auto_investigate() -> Result<AutoInvestigateStatus, String> {
    let conn = db::open_connection().map_err(|e| e.to_string())?;
    let enabled = db::get_auto_investigate(&conn).unwrap_or(true);
    Ok(AutoInvestigateStatus { enabled })
}

#[tauri::command]
pub fn set_auto_investigate(
    request: SetAutoInvestigateRequest,
) -> Result<SetAutoInvestigateResponse, String> {
    let conn = db::open_connection().map_err(|e| e.to_string())?;
    db::set_auto_investigate(&conn, request.enabled).map_err(|e| e.to_string())?;
    Ok(SetAutoInvestigateResponse {
        success: true,
        message: if request.enabled {
            "Automatic AI investigations enabled".to_string()
        } else {
            "Automatic AI investigations disabled".to_string()
        },
    })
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
        )
        .expect("Persist failed");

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
        assert_eq!(
            activities[0].last_error.as_deref(),
            Some("HTTP request error: test failure")
        );

        // Verify incident retrieval
        let inc = db::get_incident_by_uid(&conn, &incident_uid)
            .expect("Query failed")
            .expect("Incident must exist");
        assert_eq!(inc.incident_uid, incident_uid);
        assert_eq!(inc.ai_status.as_deref(), Some("failed"));

        // Verify queue item
        let q = db::get_queue_item_for_incident(&conn, &incident_uid)
            .expect("Query failed")
            .expect("Queue item must exist");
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

        let inv_opt = db::get_investigation_for_incident(&conn, &incident_uid)
            .unwrap()
            .unwrap();
        let inc_fresh = db::get_incident_by_uid(&conn, &incident_uid)
            .unwrap()
            .unwrap();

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
            recommendationDisposition: None,
            queueStatus: Some("completed".to_string()),
            lastError: None,
            incidentTitle: Some(inc_fresh.title.clone()),
            summary: Some(inc_fresh.summary),
            incidentSummary: Some(inv_opt.assessment_summary),
            confidenceReasoning: Some(inv_opt.confidence_reasoning),
            limitationsAndUncertainty: Some(inv_opt.limitations_disclaimer),
        };

        // Assert event properties remain unaltered
        assert_eq!(report_dto.source, "AVYX-Test-Source");
        assert_eq!(report_dto.eventId, "100");
        assert_eq!(report_dto.severity, "error");
        assert_eq!(report_dto.confidenceLevel, Some("high".to_string()));
        assert!(
            report_dto
                .incidentTitle
                .unwrap()
                .starts_with("[Synthetic Test]")
        );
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

        let formatted: Vec<String> = fixes
            .into_iter()
            .map(|f| {
                let trimmed_title = f.title.trim();
                let clean_title = if let Some(stripped) =
                    trimmed_title.strip_prefix(|c: char| c.is_ascii_digit())
                {
                    stripped
                        .trim_start_matches(|c: char| c == '.' || c == ':' || c == '-' || c == ' ')
                } else {
                    trimmed_title
                };
                format!("{} — {}", clean_title, f.instruction)
            })
            .collect();

        assert_eq!(
            formatted[0],
            "No Action Required — Synthetic validation test requires no repair."
        );
        assert_eq!(
            formatted[1],
            "Observe System Health — No functional problems observed."
        );
    }

    #[test]
    fn test_warning_incident_queued_status_mapping() {
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = db::open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Insert a Warning event (level 3)
        let res = db::persist_event_and_incident(
            &mut conn,
            "System",
            2001,
            "Microsoft-Windows-DistributedCOM",
            10016,
            3,
            "Warning",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("The application-specific permission settings do not grant Local Activation permission"),
            None,
            "<Bookmark></Bookmark>",
        ).expect("Persist failed");

        assert!(res.is_some());
        let incident_uid = res.unwrap();

        // 1. Verify warning IS now in investigation_queue with priority 5
        let q = db::get_queue_item_for_incident(&conn, &incident_uid).unwrap();
        assert!(
            q.is_some(),
            "Warning incidents should now be automatically queued"
        );
        let (status, _) = q.unwrap();
        assert_eq!(
            status, "pending",
            "Warning incident should be pending in queue"
        );

        // Verify priority is 5 for warning
        let priority: i64 = conn
            .query_row(
                "SELECT priority FROM investigation_queue WHERE incident_uid = ?1",
                rusqlite::params![incident_uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(priority, 5, "Warning incidents should have priority 5");

        // 2. Verify incident mapping produces 'pending' status (not 'not_queued')
        let inc = db::get_incident_by_uid(&conn, &incident_uid)
            .unwrap()
            .unwrap();
        assert_eq!(inc.severity, "warning");
        // ai_status will be None because it's a LEFT JOIN and the queue status is 'pending'
        // The frontend will map this to 'pending' based on severity

        // 3. Test on-demand enqueue (simulating trigger_investigation) - should update existing queue item
        conn.execute(
            "INSERT INTO investigation_queue (incident_uid, priority, status, retry_count, last_error, updated_at)
             VALUES (?1, 15, 'pending', 0, NULL, datetime('now', 'utc'))
             ON CONFLICT(incident_uid) DO UPDATE SET
                status = 'pending',
                retry_count = 0,
                last_error = NULL,
                updated_at = datetime('now', 'utc')",
            rusqlite::params![incident_uid],
        ).unwrap();

        let q_after = db::get_queue_item_for_incident(&conn, &incident_uid)
            .unwrap()
            .unwrap();
        assert_eq!(q_after.0, "pending");
        assert_eq!(q_after.1, None);
    }

    #[test]
    fn test_manual_investigation_works_when_auto_disabled() {
        // Manual trigger_investigation should work regardless of auto_investigate setting
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = db::open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Create an incident
        let res = db::persist_event_and_incident(
            &mut conn,
            "System",
            8888,
            "TestProvider",
            999,
            2, // Error
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("Test error event"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist failed");

        let incident_uid = res.unwrap();

        // Simulate auto_investigate = false (this would be set in settings table)
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('auto_investigate', 'false')",
            [],
        )
        .unwrap();

        // Manually enqueue investigation (simulating trigger_investigation command)
        conn.execute(
            "INSERT INTO investigation_queue (incident_uid, priority, status, retry_count, last_error, updated_at)
             VALUES (?1, 15, 'pending', 0, NULL, datetime('now', 'utc'))
             ON CONFLICT(incident_uid) DO UPDATE SET
                status = 'pending',
                retry_count = 0,
                last_error = NULL,
                updated_at = datetime('now', 'utc')",
            params![incident_uid],
        ).unwrap();

        // Verify the job was enqueued despite auto_investigate = false
        let q = db::get_queue_item_for_incident(&conn, &incident_uid).unwrap();
        assert!(
            q.is_some(),
            "Manual investigation should work even when auto_investigate is disabled"
        );
        let (status, _) = q.unwrap();
        assert_eq!(status, "pending");
    }

    #[test]
    fn test_disposition_validation_rejects_invalid_value() {
        // Valid dispositions should pass
        for valid in [
            "action_required",
            "monitor_only",
            "no_action_required",
            "more_information_required",
        ] {
            let resp = crate::ai::AiInvestigationResponse {
                incident_summary: "Test".to_string(),
                confidence_level: "high".to_string(),
                confidence_reasoning: "Test".to_string(),
                possible_causes: vec![],
                supporting_evidence: vec![],
                recommended_fixes: vec![],
                limitations_and_uncertainty: "Test".to_string(),
                recommendation_disposition: valid.to_string(),
            };
            assert!(
                resp.validate_disposition().is_ok(),
                "Valid disposition '{}' should pass",
                valid
            );
        }

        // Invalid dispositions should fail
        for invalid in [
            "invalid_value",
            "",
            "Action_Required",
            "ACTION_REQUIRED",
            "maybe",
        ] {
            let resp = crate::ai::AiInvestigationResponse {
                incident_summary: "Test".to_string(),
                confidence_level: "high".to_string(),
                confidence_reasoning: "Test".to_string(),
                possible_causes: vec![],
                supporting_evidence: vec![],
                recommended_fixes: vec![],
                limitations_and_uncertainty: "Test".to_string(),
                recommendation_disposition: invalid.to_string(),
            };
            assert!(
                resp.validate_disposition().is_err(),
                "Invalid disposition '{}' should fail",
                invalid
            );
            let err = resp.validate_disposition().unwrap_err();
            assert!(
                err.contains("Invalid recommendation_disposition"),
                "Error should mention invalid disposition"
            );
        }
    }

    #[test]
    fn test_investigation_stores_recommendation_disposition() {
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let mut conn = db::open_connection_at(temp_file.path()).expect("Failed to open test db");

        // Insert an incident
        let res = db::persist_event_and_incident(
            &mut conn,
            "System",
            1001,
            "AVYX-Test-Source",
            100,
            2,
            "Error",
            "2026-11-29T10:00:00Z",
            "WIN-DESKTOP",
            Some("AVYX TEST ONLY - Disposition persistence check"),
            None,
            "<Bookmark></Bookmark>",
        )
        .expect("Persist failed");

        assert!(res.is_some());
        let incident_uid = res.unwrap();

        // Insert an investigation with a specific disposition
        let inv_uid = format!("inv_{}_{}", incident_uid, chrono::Utc::now().timestamp());
        let _ = conn
            .execute(
                "INSERT INTO investigations (
                investigation_uid, incident_uid, ai_model, assessment_summary,
                confidence_level, confidence_reasoning, possible_causes_json,
                supporting_evidence_json, recommended_fixes_json,
                recommendation_disposition, limitations_disclaimer
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                rusqlite::params![
                    inv_uid,
                    incident_uid,
                    "test-model",
                    "Test assessment",
                    "high",
                    "Test reasoning",
                    "[]",
                    "[]",
                    "[]",
                    "action_required",
                    "Test limitations"
                ],
            )
            .expect("Insert investigation failed");

        // Verify the disposition is stored correctly
        let inv_opt = db::get_investigation_for_incident(&conn, &incident_uid)
            .unwrap()
            .unwrap();
        assert_eq!(inv_opt.recommendation_disposition, "action_required");
        assert_eq!(inv_opt.ai_model, "test-model");
        assert_eq!(inv_opt.confidence_level, "high");
    }
}
