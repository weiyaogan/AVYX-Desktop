import { useState, useEffect, useCallback, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { AppLayout } from './components/AppLayout';
import { OverviewPage } from './components/Overview/OverviewPage';
import { IncidentsPage } from './components/Incidents/IncidentsPage';
import { InvestigationPage } from './components/Investigation/InvestigationPage';
import { SettingsPage } from './components/Settings/SettingsPage';
import { MonitoringOverviewState } from './types/monitoring';
import { IncidentRecord, InvestigationReport } from './types/incidents';
import './styles/variables.css';
import './styles/layout.css';
import './styles/overview.css';
import './styles/pages.css';

const initialOverviewState: MonitoringOverviewState = {
  isConnected: false,
  statusLabel: 'Connecting to Windows Event Log...',
  sources: [
    {
      id: 'application',
      name: 'Application',
      state: 'connecting',
      stateLabel: 'Connecting...',
    },
    {
      id: 'system',
      name: 'System',
      state: 'connecting',
      stateLabel: 'Connecting...',
    },
  ],
  metrics: {
    detectedIncidents: {
      label: 'Detected incidents',
      value: null,
      note: 'Awaiting monitoring data',
    },
    criticalErrors: {
      label: 'Critical errors',
      value: null,
      note: 'Awaiting monitoring data',
    },
    aiInvestigations: {
      label: 'AI investigations',
      value: null,
      note: 'Awaiting incident analysis',
    },
  },
  recentIncidents: [],
  investigationActivities: [],
};

type TabName = 'overview' | 'incidents' | 'investigation' | 'settings';

export function App() {
  const [currentTab, setCurrentTab] = useState<TabName>('overview');
  const [overviewState, setOverviewState] = useState<MonitoringOverviewState>(initialOverviewState);
  const [incidentsList, setIncidentsList] = useState<IncidentRecord[]>([]);
  const [selectedIncidentId, setSelectedIncidentId] = useState<string | null>(null);
  const [investigationReport, setInvestigationReport] = useState<InvestigationReport | null>(null);
  const [investigationLoading, setInvestigationLoading] = useState(false);
  // User-visible error states for async fetch failures.
  const [overviewError, setOverviewError] = useState<string | null>(null);
  const [incidentsError, setIncidentsError] = useState<string | null>(null);
  const [investigationError, setInvestigationError] = useState<string | null>(null);

  // Sequence guards so older async responses cannot overwrite newer state.
  const reportRequestSeqRef = useRef(0);
  const overviewRequestSeqRef = useRef(0);
  const incidentsRequestSeqRef = useRef(0);
  // Interval ref for the non-terminal status polling fallback.
  const statusPollIntervalRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const fetchOverview = useCallback(async () => {
    try {
      const data = await invoke<MonitoringOverviewState>('get_overview_state');
      if (data) {
        overviewRequestSeqRef.current += 1;
        const seq = overviewRequestSeqRef.current;
        // Only apply if this is still the latest request
        if (seq === overviewRequestSeqRef.current) {
          setOverviewState(data);
          setOverviewError(null);
        }
      }
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err);
      console.warn('Failed to fetch overview state:', err);
      overviewRequestSeqRef.current += 1;
      const seq = overviewRequestSeqRef.current;
      if (seq === overviewRequestSeqRef.current) {
        setOverviewError(`Overview unavailable: ${message}`);
      }
    }
  }, []);

  const fetchIncidents = useCallback(async () => {
    try {
      const data = await invoke<IncidentRecord[]>('get_incidents');
      if (data) {
        incidentsRequestSeqRef.current += 1;
        const seq = incidentsRequestSeqRef.current;
        // Only apply if this is still the latest request
        if (seq === incidentsRequestSeqRef.current) {
          setIncidentsList(data);
          setIncidentsError(null);
          // Only auto-select the first incident when no incident is already selected
          // AND no investigation report is active.
          if (data.length > 0 && !selectedIncidentId && !investigationReport) {
            setSelectedIncidentId(data[0].id);
          }
        }
      }
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err);
      console.warn('Failed to fetch incidents:', err);
      incidentsRequestSeqRef.current += 1;
      const seq = incidentsRequestSeqRef.current;
      if (seq === incidentsRequestSeqRef.current) {
        setIncidentsError(`Incidents unavailable: ${message}`);
      }
    }
  }, [selectedIncidentId, investigationReport]);

  const fetchReport = useCallback(async (incidentId: string) => {
    reportRequestSeqRef.current += 1;
    const seq = reportRequestSeqRef.current;
    setInvestigationLoading(true);
    setInvestigationError(null);
    try {
      const rep = await invoke<InvestigationReport | null>('get_investigation_report', { incidentId });
      // Only apply if this is still the latest request.
      if (seq === reportRequestSeqRef.current) {
        setInvestigationReport(rep);
        if (rep === null) {
          setInvestigationError('No investigation found for this incident.');
        }
      }
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err);
      console.warn('Failed to fetch investigation report:', err);
      // Only apply error if this is still the latest request.
      if (seq === reportRequestSeqRef.current) {
        setInvestigationError(`Investigation lookup failed: ${message}`);
      }
    } finally {
      // Only clear loading if this is still the latest request.
      // Do NOT increment seq here — that would invalidate subsequent
      // fetchReport calls for the same incident.
      if (seq === reportRequestSeqRef.current) {
        setInvestigationLoading(false);
      }
    }
  }, []);

  const handleTriggerInvestigation = useCallback(async (incidentId: string) => {
    try {
      await invoke('trigger_investigation', { incidentId });
      fetchOverview();
      fetchIncidents();
      fetchReport(incidentId);
    } catch (err) {
      console.warn('Failed to trigger investigation:', err);
    }
  }, [fetchOverview, fetchIncidents, fetchReport]);

  const handleCancelInvestigation = useCallback(async (incidentId: string) => {
    try {
      await invoke('cancel_investigation');
      fetchOverview();
      fetchIncidents();
      fetchReport(incidentId);
    } catch (err) {
      console.warn('Failed to cancel investigation:', err);
    }
  }, [fetchOverview, fetchIncidents, fetchReport]);

  useEffect(() => {
    fetchOverview();
    fetchIncidents();
  }, [fetchOverview, fetchIncidents]);

  useEffect(() => {
    if (selectedIncidentId) {
      setInvestigationReport(null);
      fetchReport(selectedIncidentId);
    } else {
      setInvestigationReport(null);
    }
  }, [selectedIncidentId, fetchReport]);

  useEffect(() => {
    // Listen for live backend events emitted by Windows Event Log monitor & AI engine
    let unlistenIncident: (() => void) | undefined;
    let unlistenIngested: (() => void) | undefined;
    let unlistenInvestigation: (() => void) | undefined;
    let unlistenStarted: (() => void) | undefined;
    let unlistenFailed: (() => void) | undefined;
    let unlistenEnqueued: (() => void) | undefined;

    const refreshAll = () => {
      fetchOverview();
      fetchIncidents();
      if (selectedIncidentId) {
        fetchReport(selectedIncidentId);
      }
    };

    listen('avyx://incident_detected', () => {
      fetchOverview();
      fetchIncidents();
    }).then((un) => {
      unlistenIncident = un;
    }).catch(() => {});

    listen('avyx://event_ingested', () => {
      fetchOverview();
    }).then((un) => {
      unlistenIngested = un;
    }).catch(() => {});

    listen('avyx://investigation_completed', () => {
      refreshAll();
    }).then((un) => {
      unlistenInvestigation = un;
    }).catch(() => {});

    listen('avyx://investigation_started', () => {
      refreshAll();
    }).then((un) => {
      unlistenStarted = un;
    }).catch(() => {});

    listen('avyx://investigation_failed', () => {
      refreshAll();
    }).then((un) => {
      unlistenFailed = un;
    }).catch(() => {});

    listen('avyx://investigation_enqueued', () => {
      refreshAll();
    }).then((un) => {
      unlistenEnqueued = un;
    }).catch(() => {});

    return () => {
      if (unlistenIncident) unlistenIncident();
      if (unlistenIngested) unlistenIngested();
      if (unlistenInvestigation) unlistenInvestigation();
      if (unlistenStarted) unlistenStarted();
      if (unlistenFailed) unlistenFailed();
      if (unlistenEnqueued) unlistenEnqueued();
    };
  }, [fetchOverview, fetchIncidents, fetchReport, selectedIncidentId]);

  // Clear the status poll when unmounting or when the selection changes.
  const clearStatusPoll = useCallback(() => {
    if (statusPollIntervalRef.current !== null) {
      clearInterval(statusPollIntervalRef.current);
      statusPollIntervalRef.current = null;
    }
  }, []);

  useEffect(() => {
    return () => {
      clearStatusPoll();
    };
  }, [clearStatusPoll]);

  // Poll while the selected investigation is in a non-terminal state so the UI
  // reflects the actual database state even if a Tauri event is missed.
  useEffect(() => {
    clearStatusPoll();

    const status = investigationReport?.queueStatus;
    if (
      selectedIncidentId &&
      (status === 'pending' || status === 'in_progress' || status === 'pending_key')
    ) {
      statusPollIntervalRef.current = setInterval(() => {
        fetchReport(selectedIncidentId);
      }, 5000);
    }
  }, [selectedIncidentId, investigationReport?.queueStatus, fetchReport, clearStatusPoll]);

  const availableIncidents = incidentsList;

  const errorBanner = (message: string | null) => (
    message ? (
      <div
        className="form-message error"
        role="alert"
        style={{
          padding: '12px 16px',
          margin: '0 16px 12px',
          background: '#fee2e2',
          color: '#991b1b',
          border: '1px solid #fecaca',
          borderRadius: '6px',
          fontSize: '14px',
        }}
      >
        {message}
      </div>
    ) : null
  );

  return (
    <AppLayout
      currentTab={currentTab}
      onTabChange={setCurrentTab}
      sources={overviewState.sources}
    >
      {overviewError && errorBanner(overviewError)}
      {currentTab === 'overview' && (
        <OverviewPage
          state={overviewState}
          onSelectIncident={(incident) => {
            setSelectedIncidentId(incident.id);
            setCurrentTab('incidents');
          }}
          onSelectActivity={(act) => {
            setSelectedIncidentId(act.incidentId);
            setCurrentTab('investigation');
          }}
        />
      )}
      {incidentsError && errorBanner(incidentsError)}
      {currentTab === 'incidents' && (
        <IncidentsPage
          incidents={availableIncidents}
          isMonitoringConnected={overviewState.isConnected}
          selectedIncidentId={selectedIncidentId}
          onSelectIncidentId={(id) => {
            setSelectedIncidentId(id);
          }}
          onNavigateToInvestigation={(id) => {
            setSelectedIncidentId(id);
            setCurrentTab('investigation');
          }}
          onTriggerInvestigation={handleTriggerInvestigation}
        />
      )}
      {investigationError && errorBanner(investigationError)}
      {currentTab === 'investigation' && (
        <InvestigationPage
          currentReport={investigationReport}
          incidents={availableIncidents}
          selectedIncidentId={selectedIncidentId}
          onSelectIncidentId={(id) => {
            setSelectedIncidentId(id);
          }}
          onTriggerInvestigation={handleTriggerInvestigation}
          onCancelInvestigation={handleCancelInvestigation}
          isLoading={investigationLoading}
        />
      )}
      {currentTab === 'settings' && (
        <SettingsPage />
      )}
    </AppLayout>
  );
}

export default App;
