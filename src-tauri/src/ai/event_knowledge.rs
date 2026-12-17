//! Event Knowledge System for AVYX Windows Diagnostics.
//!
//! This module maintains verified definitions of Windows events so that AVYX can
//! interpret events accurately instead of treating Event ID alone as sufficient
//! diagnostic information.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Classification of a piece of evidence within an investigation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceClassification {
    #[default]
    Unknown,
    /// Directly supported by the event message or named EventData field.
    ObservedFact,
    /// Supported by an authoritative event definition or technical reference.
    VerifiedTechnicalMeaning,
    /// Plausible cause that is not yet proven.
    PossibleExplanation,
}

/// Dual confidence: separates confidence in understanding the event
/// from confidence in identifying the actual root cause.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub struct DualConfidence {
    pub event_understanding: ConfidenceLevel,
    pub root_cause: ConfidenceLevel,
    pub reasoning: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ConfidenceLevel {
    #[default]
    Low,
    Medium,
    High,
}

/// Action category for the future remediation model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ActionCategory {
    #[default]
    ReadOnlyCheck,
    LowRiskCorrective,
    SystemLevelChange,
    HighRisk,
}

/// Verified definition of a Windows event.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventDefinition {
    pub provider: String,
    pub event_id: u32,
    pub event_version: Option<u32>,
    pub display_name: String,
    pub description: String,
    pub establishes: Vec<String>,
    pub does_not_establish: Vec<String>,
    pub event_data_fields: HashMap<String, FieldDefinition>,
    pub common_explanations: Vec<String>,
    pub verification_methods: Vec<String>,
    pub sources: Vec<String>,
}

/// Definition of a single EventData field.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldDefinition {
    pub field_name: String,
    pub field_type: String,
    pub description: String,
    pub is_optional: bool,
    pub semantic_meaning: Option<String>,
}

/// Registry of known event definitions.
pub struct EventKnowledge {
    events: HashMap<(String, u32), EventDefinition>,
}

impl EventKnowledge {
    pub fn new() -> Self {
        let mut events = HashMap::new();
        events.insert(
            (".NET Runtime".to_string(), 1000),
            EventDefinition {
                provider: ".NET Runtime".to_string(),
                event_id: 1000,
                event_version: None,
                display_name: ".NET Runtime Error".to_string(),
                description: "A .NET Runtime application experienced a fault or error condition."
                    .to_string(),
                establishes: vec![
                    "A .NET Runtime application encountered an error condition.".to_string(),
                ],
                does_not_establish: vec![
                    "The specific application that crashed (requires examining message text)."
                        .to_string(),
                    "The root cause of the error (requires stack trace or additional context)."
                        .to_string(),
                    "Whether the system is broadly unstable.".to_string(),
                ],
                event_data_fields: HashMap::from([
                    (
                        "FaultingApplicationName".to_string(),
                        FieldDefinition {
                            field_name: "FaultingApplicationName".to_string(),
                            field_type: "string".to_string(),
                            description: "Name of the application that faulted.".to_string(),
                            is_optional: false,
                            semantic_meaning: None,
                        },
                    ),
                    (
                        "FaultingModuleName".to_string(),
                        FieldDefinition {
                            field_name: "FaultingModuleName".to_string(),
                            field_type: "string".to_string(),
                            description: "Name of the module where the fault occurred.".to_string(),
                            is_optional: true,
                            semantic_meaning: None,
                        },
                    ),
                    (
                        "ExceptionCode".to_string(),
                        FieldDefinition {
                            field_name: "ExceptionCode".to_string(),
                            field_type: "hex".to_string(),
                            description:
                                "Win32 exception code (e.g., 0xc0000005 = access violation)."
                                    .to_string(),
                            is_optional: true,
                            semantic_meaning: None,
                        },
                    ),
                ]),
                common_explanations: vec![
                    "Application code encountered an unhandled exception.".to_string(),
                    "A faulting module (DLL) caused an access violation.".to_string(),
                    "Resource exhaustion or environment issue.".to_string(),
                ],
                verification_methods: vec![
                    "Check Windows Event Log for related Application errors around the same time."
                        .to_string(),
                    "Review application-specific logs for stack traces.".to_string(),
                    "Check if the application is still functioning after the error.".to_string(),
                ],
                sources: vec![
                    "Microsoft .NET Runtime documentation (unverified documentation reference)"
                        .to_string(),
                    "Windows Event Viewer documentation (unverified documentation reference)"
                        .to_string(),
                ],
            },
        );
        events.insert(
            ("Microsoft-Windows-DistributedCOM".to_string(), 10016),
            EventDefinition {
                provider: "Microsoft-Windows-DistributedCOM".to_string(),
                event_id: 10016,
                event_version: None,
                display_name: "DCOM Activation Permission".to_string(),
                description: "The application-specific permission settings do not grant Local Activation permission for a COM Server application.".to_string(),
                establishes: vec!["A COM server application attempted local activation.".to_string(), "The caller did not have the required Local Activation permission.".to_string(), "The activation fell back to an alternate permitted method.".to_string()],
                does_not_establish: vec!["The COM server application is broken or malfunctioning.".to_string(), "A security compromise occurred.".to_string(), "The user needs to modify DCOM permissions.".to_string(), "A functional problem exists (many are benign by design).".to_string()],
                event_data_fields: HashMap::from([
                    ("CLSID".to_string(), FieldDefinition { field_name: "CLSID".to_string(), field_type: "guid".to_string(), description: "Class identifier of the COM server.".to_string(), is_optional: false, semantic_meaning: None }),
                    ("APPID".to_string(), FieldDefinition { field_name: "APPID".to_string(), field_type: "guid".to_string(), description: "Application identifier of the COM server.".to_string(), is_optional: true, semantic_meaning: None }),
                    ("AppName".to_string(), FieldDefinition { field_name: "AppName".to_string(), field_type: "string".to_string(), description: "Friendly name of the COM server application.".to_string(), is_optional: true, semantic_meaning: None }),
                ]),
                common_explanations: vec!["Benign platform behavior where components try to activate before falling back to an alternate permitted method.".to_string(), "Missing or incorrect permission settings for a specific COM component.".to_string(), "A service or application that needs activation permissions it does not have.".to_string()],
                verification_methods: vec!["Check whether the affected application or component actually functions.".to_string(), "Look for related functional failures reported by the user.".to_string(), "Review Windows Update status if the issue coincides with updates.".to_string()],
                sources: vec!["Microsoft Knowledge Base: DCOM Event 10016 (unverified documentation reference)".to_string(), "Microsoft Docs: DistributedCOM event logging (unverified documentation reference)".to_string()],
            },
        );
        events.insert(
            ("Microsoft-Windows-DistributedCOM".to_string(), 10010),
            EventDefinition {
                provider: "Microsoft-Windows-DistributedCOM".to_string(),
                event_id: 10010,
                event_version: None,
                display_name: "DCOM Server Registration Timeout".to_string(),
                description:
                    "The server did not register with DCOM within the required timeout period."
                        .to_string(),
                establishes: vec![
                    "A DCOM server application did not register within the activation timeout."
                        .to_string(),
                ],
                does_not_establish: vec![
                    "The DCOM subsystem is broken.".to_string(),
                    "Windows Search or the associated application is malfunctioning.".to_string(),
                    "DCOM permissions need to be changed.".to_string(),
                ],
                event_data_fields: HashMap::from([(
                    "Server".to_string(),
                    FieldDefinition {
                        field_name: "Server".to_string(),
                        field_type: "string".to_string(),
                        description: "Server application identifier that timed out.".to_string(),
                        is_optional: false,
                        semantic_meaning: None,
                    },
                )]),
                common_explanations: vec![
                    "A single startup timeout that resolved on its own.".to_string(),
                    "The server application was slow to initialize.".to_string(),
                    "A transient resource contention issue.".to_string(),
                ],
                verification_methods: vec![
                    "Check whether Windows Search and associated functionality work normally."
                        .to_string(),
                    "Look for recurrence of the timeout event.".to_string(),
                    "Check for related functional problems reported by the user.".to_string(),
                ],
                sources: vec![
                    "Microsoft Docs: DCOM Event 10010 (unverified documentation reference)"
                        .to_string(),
                ],
            },
        );
        events.insert(
            ("Microsoft-Windows-Time-Service".to_string(), 52),
            EventDefinition {
                provider: "Microsoft-Windows-Time-Service".to_string(),
                event_id: 52,
                event_version: None,
                display_name: "Time Service Set the Time".to_string(),
                description: "The time service has set the system clock with a specified offset."
                    .to_string(),
                establishes: vec![
                    "The Windows Time service adjusted the system clock.".to_string(),
                ],
                does_not_establish: vec![
                    "The exact offset value without examining the TimeOffsetSeconds field."
                        .to_string(),
                    "A persistent clock problem (could be a one-time correction).".to_string(),
                    "The system time is wrong now.".to_string(),
                ],
                event_data_fields: HashMap::from([(
                    "TimeOffsetSeconds".to_string(),
                    FieldDefinition {
                        field_name: "TimeOffsetSeconds".to_string(),
                        field_type: "integer".to_string(),
                        description:
                            "The time offset in seconds that was applied to the system clock."
                                .to_string(),
                        is_optional: false,
                        semantic_meaning: None,
                    },
                )]),
                common_explanations: vec![
                    "System clock was significantly out of sync and Windows Time corrected it."
                        .to_string(),
                    "The system was offline for an extended period and caught up on boot."
                        .to_string(),
                    "The CMOS/RTC battery is weak and the clock drifted.".to_string(),
                    "In a virtual machine, host time synchronization corrected the guest clock."
                        .to_string(),
                ],
                verification_methods: vec![
                    "Run 'w32tm /query /status' to check current time service status.".to_string(),
                    "Look for later successful time synchronization events (Event ID 35 or 47)."
                        .to_string(),
                    "Check for related time-change events around the same timestamp.".to_string(),
                ],
                sources: vec!["Microsoft Docs: Windows Time Service Event 52 (unverified documentation reference)".to_string()],
            },
        );
        events.insert(
            ("Microsoft-Windows-Time-Service".to_string(), 134),
            EventDefinition {
                provider: "Microsoft-Windows-Time-Service".to_string(),
                event_id: 134,
                event_version: None,
                display_name: "Time Service DNS Resolution Failure".to_string(),
                description: "The time service could not resolve the DNS name of the configured time provider.".to_string(),
                establishes: vec!["DNS name resolution failed for the configured NTP time server.".to_string(), "The time service could not reach its configured time provider via DNS.".to_string()],
                does_not_establish: vec!["A general internet outage.".to_string(), "DNS cache corruption.".to_string(), "The NTP server itself is down (only DNS resolution failed).".to_string(), "The time service is permanently broken.".to_string()],
                event_data_fields: HashMap::from([
                    ("ErrorMessage".to_string(), FieldDefinition { field_name: "ErrorMessage".to_string(), field_type: "string".to_string(), description: "The DNS error message (e.g., 'No such host is known').".to_string(), is_optional: false, semantic_meaning: None }),
                    ("RetryMinutes".to_string(), FieldDefinition { field_name: "RetryMinutes".to_string(), field_type: "integer".to_string(), description: "The retry interval in minutes before the next attempt.".to_string(), is_optional: true, semantic_meaning: None }),
                    ("DomainPeer".to_string(), FieldDefinition { field_name: "DomainPeer".to_string(), field_type: "string".to_string(), description: "The NTP peer/server name (may include flags like ',0x9').".to_string(), is_optional: false, semantic_meaning: None }),
                ]),
                common_explanations: vec!["Transient DNS resolution failure (momentary network glitch).".to_string(), "Configured DNS server is temporarily unresponsive.".to_string(), "Network path to DNS server is blocked or slow.".to_string(), "The target hostname is temporarily unresolvable.".to_string()],
                verification_methods: vec!["Run 'Resolve-DnsName <time server>' to check current DNS resolution.".to_string(), "Run 'w32tm /query /status' to check Windows Time service status.".to_string(), "Look for later successful time synchronization events (Event ID 35 or 47).".to_string(), "Check if other DNS lookups work on the system.".to_string()],
                sources: vec!["Microsoft Docs: Windows Time Service Event 134 (unverified documentation reference)".to_string()],
            },
        );
        events.insert(
            ("BTHUSB".to_string(), 34),
            EventDefinition {
                provider: "BTHUSB".to_string(),
                event_id: 34,
                event_version: None,
                display_name: "Bluetooth LE Controller State".to_string(),
                description: "The local Bluetooth adapter does not support a required Low Energy controller state for peripheral mode.".to_string(),
                establishes: vec!["The Bluetooth adapter lacks a required Low Energy controller state.".to_string(), "Low Energy peripheral role functionality will not be available.".to_string()],
                does_not_establish: vec!["Ordinary Bluetooth operation is broken.".to_string(), "A driver fault exists (could be a hardware limitation).".to_string(), "Bluetooth cannot be used at all (central role may still work).".to_string()],
                event_data_fields: HashMap::from([
                    ("RequiredStateMask".to_string(), FieldDefinition { field_name: "RequiredStateMask".to_string(), field_type: "hex".to_string(), description: "Minimum required supported state mask.".to_string(), is_optional: false, semantic_meaning: None }),
                    ("CurrentStateMask".to_string(), FieldDefinition { field_name: "CurrentStateMask".to_string(), field_type: "hex".to_string(), description: "Current state mask supported by the adapter.".to_string(), is_optional: false, semantic_meaning: None }),
                ]),
                common_explanations: vec!["The Bluetooth adapter hardware does not support Low Energy peripheral mode.".to_string(), "This is a hardware capability limitation, not a functional failure.".to_string(), "The user may not need peripheral mode functionality.".to_string()],
                verification_methods: vec!["Check whether the user's intended Bluetooth functions work normally.".to_string(), "Verify that Bluetooth central/scanning mode works.".to_string(), "Check if any Bluetooth LE peripheral features are actually needed.".to_string()],
                sources: vec!["Microsoft Docs: BTHUSB Event 34 (unverified documentation reference)".to_string()],
            },
        );
        events.insert(
            ("Microsoft-Windows-DNS-Client".to_string(), 1014),
            EventDefinition {
                provider: "Microsoft-Windows-DNS-Client".to_string(),
                event_id: 1014,
                event_version: None,
                display_name: "DNS Name Resolution Timeout".to_string(),
                description: "The DNS client could not resolve a name because none of the configured DNS servers responded within the required period.".to_string(),
                establishes: vec!["DNS name resolution failed for a specific hostname.".to_string(), "None of the configured DNS servers responded within the required timeout period.".to_string()],
                does_not_establish: vec!["A general internet outage.".to_string(), "DNS cache corruption.".to_string(), "The target hostname does not exist (only that DNS resolution timed out).".to_string(), "The DNS server itself is down (could be network path, firewall, etc.).".to_string(), "Successful DNS lookup of the target hostname.".to_string()],
                event_data_fields: HashMap::from([
                    ("QueryName".to_string(), FieldDefinition { field_name: "QueryName".to_string(), field_type: "string".to_string(), description: "The hostname that failed to resolve.".to_string(), is_optional: false, semantic_meaning: None }),
                    ("ParameterLength".to_string(), FieldDefinition { field_name: "ParameterLength".to_string(), field_type: "integer".to_string(), description: "Length of the parameter data in bytes.".to_string(), is_optional: true, semantic_meaning: None }),
                ]),
                common_explanations: vec!["Transient DNS resolution failure (momentary network glitch).".to_string(), "Configured DNS server is temporarily unresponsive.".to_string(), "Network path to DNS server is blocked or slow.".to_string(), "The target hostname is temporarily unresolvable.".to_string()],
                verification_methods: vec!["Run 'Resolve-DnsName <hostname>' to check current DNS resolution.".to_string(), "Check if other DNS lookups work on the system.".to_string(), "Look for recurring DNS timeout events (pattern vs. one-off).".to_string(), "Review the configured DNS servers in network settings.".to_string()],
                sources: vec!["Microsoft Docs: DNS Client Event 1014 (unverified documentation reference)".to_string()],
            },
        );
        events.insert(
            ("Microsoft-Windows-RestartManager".to_string(), 10006),
            EventDefinition {
                provider: "Microsoft-Windows-RestartManager".to_string(),
                event_id: 10006,
                event_version: None,
                display_name: "Application Could Not Be Shut Down by Restart Manager".to_string(),
                description: "Restart Manager could not shut down an application or service. This typically occurs during an installation or update when an application cannot be closed. Restart Manager is a Windows API technology for managing application shutdown and restart during installations and updates. It is not a Windows service named 'Restart Manager'. The separate RmSvc service (Radio Management and Airplane Mode Service) is unrelated to Restart Manager events.".to_string(),
                establishes: vec![
                    "An application or service could not be shut down by Restart Manager.".to_string(),
                    "The event originated from the Microsoft-Windows-RestartManager provider.".to_string(),
                ],
                does_not_establish: vec![
                    "Windows system corruption.".to_string(),
                    "A Windows service failure.".to_string(),
                    "An application crash.".to_string(),
                    "The RmSvc service is involved or misconfigured (RmSvc is a separate, unrelated service).".to_string(),
                    "The specific application or service that could not be shut down (requires examining DisplayName/FullPath event data fields).".to_string(),
                    "An installer or update was involved (possible but not confirmed by this event alone).".to_string(),
                ],
                event_data_fields: HashMap::from([
                    (
                        "DisplayName".to_string(),
                        FieldDefinition {
                            field_name: "DisplayName".to_string(),
                            field_type: "string".to_string(),
                            description: "Display name of the application that could not be shut down.".to_string(),
                            is_optional: true,
                            semantic_meaning: None,
                        },
                    ),
                    (
                        "FullPath".to_string(),
                        FieldDefinition {
                            field_name: "FullPath".to_string(),
                            field_type: "string".to_string(),
                            description: "Full path to the application executable that could not be shut down.".to_string(),
                            is_optional: true,
                            semantic_meaning: None,
                        },
                    ),
                    (
                        "Status".to_string(),
                        FieldDefinition {
                            field_name: "Status".to_string(),
                            field_type: "string".to_string(),
                            description: "Status code returned by Restart Manager for the shutdown operation.".to_string(),
                            is_optional: true,
                            semantic_meaning: None,
                        },
                    ),
                    (
                        "RmSessionId".to_string(),
                        FieldDefinition {
                            field_name: "RmSessionId".to_string(),
                            field_type: "string".to_string(),
                            description: "Restart Manager session identifier for correlating related Restart Manager events.".to_string(),
                            is_optional: true,
                            semantic_meaning: None,
                        },
                    ),
                ]),
                common_explanations: vec![
                    "An application or service being installed or updated could not be shut down by Restart Manager.".to_string(),
                    "A running application held files or resources needed by an installer or update.".to_string(),
                    "A transient shutdown failure that may resolve on retry or reboot.".to_string(),
                ],
                verification_methods: vec![
                    "Open Event Viewer and examine the General and Details/XML tabs for the full event data fields (DisplayName, FullPath, Status, RmSessionId).".to_string(),
                    "Look for related Restart Manager events (10002, 10005, 10006, 10007) around the same timestamp.".to_string(),
                    "Check whether the affected application or service actually functions normally.".to_string(),
                    "Examine nearby installer or update events only if timestamps and context support correlation.".to_string(),
                ],
                sources: vec![
                    "Microsoft Restart Manager API overview (unverified documentation reference)".to_string(),
                    "Microsoft Docs: Radio Management service (RmSvc) - separate from Restart Manager (unverified documentation reference)".to_string(),
                ],
            },
        );
        EventKnowledge { events }
    }

    pub fn lookup(&self, provider: &str, event_id: u32) -> Option<&EventDefinition> {
        self.events.get(&(provider.to_string(), event_id))
    }
}

impl Default for EventKnowledge {
    fn default() -> Self {
        Self::new()
    }
}
