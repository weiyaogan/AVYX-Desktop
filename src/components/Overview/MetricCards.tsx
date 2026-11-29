import React from 'react';
import { IncidentsIcon, AiSparkIcon } from '../Icons';
import { MetricSummary } from '../../types/monitoring';

interface MetricCardsProps {
  detectedIncidents: MetricSummary;
  criticalErrors: MetricSummary;
  aiInvestigations: MetricSummary;
}

export const MetricCards: React.FC<MetricCardsProps> = ({
  detectedIncidents,
  criticalErrors,
  aiInvestigations,
}) => {
  const renderValue = (val: number | null) => {
    return val === null ? '—' : val.toLocaleString();
  };

  return (
    <section className="metrics" aria-label="Incident summary">
      <article className="metric">
        <div className="metric-top">
          <span className="metric-label">{detectedIncidents.label}</span>
          <span className="metric-icon" aria-hidden="true">
            <IncidentsIcon />
          </span>
        </div>
        <div>
          <div className="metric-value">{renderValue(detectedIncidents.value)}</div>
          <div className="metric-note">{detectedIncidents.note}</div>
        </div>
      </article>

      <article className="metric">
        <div className="metric-top">
          <span className="metric-label">{criticalErrors.label}</span>
          <span className="metric-icon" aria-hidden="true">
            <IncidentsIcon />
          </span>
        </div>
        <div>
          <div className="metric-value">{renderValue(criticalErrors.value)}</div>
          <div className="metric-note">{criticalErrors.note}</div>
        </div>
      </article>

      <article className="metric">
        <div className="metric-top">
          <span className="metric-label">{aiInvestigations.label}</span>
          <span className="metric-icon" aria-hidden="true">
            <AiSparkIcon />
          </span>
        </div>
        <div>
          <div className="metric-value">{renderValue(aiInvestigations.value)}</div>
          <div className="metric-note">{aiInvestigations.note}</div>
        </div>
      </article>
    </section>
  );
};
