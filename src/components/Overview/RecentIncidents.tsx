import React from 'react';
import { EmptyDocIcon } from '../Icons';
import { IncidentRecord } from '../../types/incidents';

interface RecentIncidentsProps {
  incidents: IncidentRecord[];
  onSelectIncident?: (incident: IncidentRecord) => void;
}

export const RecentIncidents: React.FC<RecentIncidentsProps> = ({
  incidents,
  onSelectIncident,
}) => {
  return (
    <article className="section-card">
      <div className="section-head">
        <h2 className="section-title">Recent incidents</h2>
        <span className="section-kicker">Latest detections</span>
      </div>
      {incidents.length === 0 ? (
        <div className="empty-state">
          <div className="empty-icon" aria-hidden="true">
            <EmptyDocIcon />
          </div>
          <p className="empty-title">No incidents recorded</p>
          <p className="empty-description">
            When Windows reports a significant error, AVYX will capture it and show
            it here.
          </p>
        </div>
      ) : (
        <div className="section-body">
          <div className="recent-incidents-list">
            {incidents.map((incident) => (
              <div
                key={incident.id}
                className="recent-incident-item"
                onClick={() => onSelectIncident?.(incident)}
                role="button"
                tabIndex={0}
              >
                <div className="recent-incident-top">
                  <span className={`badge severity-${incident.severity}`}>
                    {incident.severity.toUpperCase()}
                  </span>
                  <span className="recent-incident-time">
                    {new Date(incident.detectedAt).toLocaleString()}
                  </span>
                </div>
                <h4 className="recent-incident-title">{incident.eventName}</h4>
                <div className="recent-incident-meta">
                  <span>Source: <strong>{incident.source}</strong></span>
                  {incident.eventId !== undefined && incident.eventId !== null && (
                    <span>Event ID: <strong>{incident.eventId}</strong></span>
                  )}
                  {incident.investigationStatus && (
                    <span className={`badge ai-status-${incident.investigationStatus}`}>
                      AI: {incident.investigationStatus === 'not_queued' ? 'On demand' : incident.investigationStatus === 'in_progress' ? 'Analyzing' : incident.investigationStatus}
                    </span>
                  )}
                </div>
                {incident.description && (
                  <p className="recent-incident-desc">{incident.description}</p>
                )}
              </div>
            ))}
          </div>
        </div>
      )}
    </article>
  );
};
