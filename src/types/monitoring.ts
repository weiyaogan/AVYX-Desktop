import { IncidentRecord } from './incidents';

export type ConnectionState = 'connected' | 'disconnected' | 'connecting' | 'error';

export interface LogSourceStatus {
  id: 'application' | 'system';
  name: string;
  state: ConnectionState;
  stateLabel: string;
}

export interface MetricSummary {
  label: string;
  value: number | null; // null indicates unavailable / awaiting backend data
  note: string;
}

export interface InvestigationActivityItem {
  id: string;
  incidentId: string;
  title: string;
  status: string;
  statusLabel: string;
  timestamp: string;
  detail?: string | null;
}

export interface MonitoringOverviewState {
  isConnected: boolean;
  statusLabel: string;
  sources: LogSourceStatus[];
  metrics: {
    detectedIncidents: MetricSummary;
    criticalErrors: MetricSummary;
    aiInvestigations: MetricSummary;
  };
  recentIncidents: IncidentRecord[];
  investigationActivities: InvestigationActivityItem[];
}
