import { useState, useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { AppLayout } from './components/AppLayout';
import { OverviewPage } from './components/Overview/OverviewPage';
import { IncidentsPage } from './components/Incidents/IncidentsPage';
import { InvestigationPage } from './components/Investigation/InvestigationPage';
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

export function App() {
  const [currentTab, setCurrentTab] = useState<'overview' | 'incidents' | 'investigation'>('overview');
  const [overviewState, setOverviewState] = useState<MonitoringOverviewState>(initialOverviewState);
  const [incidentsList, setIncidentsList] = useState<IncidentRecord[]>([]);
  const [selectedIncidentId, setSelectedIncidentId] = useState<string | null>(null);
  const [investigationReport, setInvestigationReport] = useState<InvestigationReport | null>(null);

  const fetchOverview = useCallback(async () => {
    try {
      const data = await invoke<MonitoringOverviewState>('get_overview_state');
      if (data) {
        setOverviewState(data);
      }
    } catch (err) {
      console.warn('Failed to fetch overview state:', err);
    }
  }, []);

  const fetchIncidents = useCallback(async () => {
    try {
      const data = await invoke<IncidentRecord[]>('get_incidents');
      if (data) {
        setIncidentsList(data);
        if (data.length > 0 && !selectedIncidentId) {
          setSelectedIncidentId(data[0].id);
        }
      }
    } catch (err) {
      console.warn('Failed to fetch incidents:', err);
    }
  }, [selectedIncidentId]);

  const fetchReport = useCallback(async (incidentId: string) => {
    try {
      const rep = await invoke<InvestigationReport | null>('get_investigation_report', { incidentId });
      setInvestigationReport(rep);
    } catch (err) {
      console.warn('Failed to fetch investigation report:', err);
    }
  }, []);

  useEffect(() => {
    fetchOverview();
    fetchIncidents();
  }, [fetchOverview, fetchIncidents]);

  useEffect(() => {
    if (selectedIncidentId) {
      fetchReport(selectedIncidentId);
    }
  }, [selectedIncidentId, fetchReport]);

  useEffect(() => {
    // Listen for live backend events emitted by Windows Event Log monitor & AI engine
    let unlistenIncident: (() => void) | undefined;
    let unlistenIngested: (() => void) | undefined;
    let unlistenInvestigation: (() => void) | undefined;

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
      fetchOverview();
      fetchIncidents();
      if (selectedIncidentId) {
        fetchReport(selectedIncidentId);
      }
    }).then((un) => {
      unlistenInvestigation = un;
    }).catch(() => {});

    return () => {
      if (unlistenIncident) unlistenIncident();
      if (unlistenIngested) unlistenIngested();
      if (unlistenInvestigation) unlistenInvestigation();
    };
  }, [fetchOverview, fetchIncidents, fetchReport, selectedIncidentId]);

  const availableIncidents = incidentsList.length > 0 ? incidentsList : overviewState.recentIncidents;

  return (
    <AppLayout
      currentTab={currentTab}
      onTabChange={setCurrentTab}
      sources={overviewState.sources}
    >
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
        />
      )}
      {currentTab === 'investigation' && (
        <InvestigationPage
          currentReport={investigationReport}
          incidents={availableIncidents}
          selectedIncidentId={selectedIncidentId}
          onSelectIncidentId={(id) => {
            setSelectedIncidentId(id);
          }}
        />
      )}
    </AppLayout>
  );
}

export default App;
