import React from 'react';
import { OverviewHeader } from './OverviewHeader';
import { MonitoringHero } from './MonitoringHero';
import { MetricCards } from './MetricCards';
import { RecentIncidents } from './RecentIncidents';
import { MonitoringSources } from './MonitoringSources';
import { InvestigationActivity } from './InvestigationActivity';
import { ShieldCheckIcon } from '../Icons';
import { MonitoringOverviewState, InvestigationActivityItem } from '../../types/monitoring';
import { IncidentRecord } from '../../types/incidents';

interface OverviewPageProps {
  state: MonitoringOverviewState;
  onSelectIncident?: (incident: IncidentRecord) => void;
  onSelectActivity?: (activity: InvestigationActivityItem) => void;
}

export const OverviewPage: React.FC<OverviewPageProps> = ({
  state,
  onSelectIncident,
  onSelectActivity,
}) => {
  return (
    <main className="main" aria-label="Overview dashboard">
      <OverviewHeader
        isConnected={state.isConnected}
        statusLabel={state.statusLabel}
      />

      <MonitoringHero isConnected={state.isConnected} />

      <MetricCards
        detectedIncidents={state.metrics.detectedIncidents}
        criticalErrors={state.metrics.criticalErrors}
        aiInvestigations={state.metrics.aiInvestigations}
      />

      <section className="content-grid">
        <RecentIncidents
          incidents={state.recentIncidents}
          onSelectIncident={onSelectIncident}
        />
        <MonitoringSources sources={state.sources} />
      </section>

      <InvestigationActivity
        activities={state.investigationActivities}
        onSelectActivity={onSelectActivity}
      />

      <footer className="footer-note">
        <ShieldCheckIcon aria-hidden="true" />
        <span>
          Diagnostic data stays local unless cloud AI analysis is explicitly enabled.
        </span>
      </footer>
    </main>
  );
};
