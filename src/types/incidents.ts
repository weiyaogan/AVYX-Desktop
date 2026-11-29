export type SeverityFilter = 'all' | 'critical' | 'errors' | 'warnings';

export interface IncidentRecord {
  id: string;
  severity: 'critical' | 'error' | 'warning' | 'info';
  eventName: string;
  source: string;
  eventId?: number | string;
  detectedAt: string;
  status: string;
  description?: string;
  investigationStatus?: string;
}

export interface InvestigationReport {
  incidentId: string;
  source: string;
  eventId: string;
  severity: string;
  confidenceLevel?: string | null;
  recordedTime: string;
  status: string;
  possibleCauses: Array<{ title: string; confidence: string }>;
  evidence: string[];
  recommendedFixes: string[];
  queueStatus?: string;
  lastError?: string | null;
  incidentTitle?: string;
  summary?: string;
}
