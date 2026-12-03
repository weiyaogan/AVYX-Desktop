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

export interface PossibleCause {
  title: string;
  likelihood: 'high' | 'medium' | 'low';
  explanation: string;
}

export interface RecommendedFix {
  step: number;
  title: string;
  instruction: string;
  requires_admin: boolean;
  risk_level: 'low' | 'medium' | 'high';
  rollback_steps?: string;
}

export interface InvestigationReport {
  incidentId: string;
  source: string;
  eventId: string;
  severity: string;
  confidenceLevel?: string | null;
  recordedTime: string;
  status: string;
  possibleCauses: PossibleCause[];
  evidence: string[];
  recommendedFixes: RecommendedFix[];
  recommendationDisposition?: 'action_required' | 'monitor_only' | 'no_action_required' | 'more_information_required';
  queueStatus?: string;
  lastError?: string | null;
  incidentTitle?: string;
  summary?: string;
  incidentSummary?: string;
  confidenceReasoning?: string;
  limitationsAndUncertainty?: string;
}
