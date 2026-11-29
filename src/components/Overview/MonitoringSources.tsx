import React from 'react';
import { ApplicationLogIcon, SystemLogIcon } from '../Icons';
import { LogSourceStatus } from '../../types/monitoring';

interface MonitoringSourcesProps {
  sources: LogSourceStatus[];
}

export const MonitoringSources: React.FC<MonitoringSourcesProps> = ({ sources }) => {
  return (
    <article className="section-card source-card">
      <div className="section-head">
        <h2 className="section-title">Monitoring sources</h2>
        <span className="section-kicker">Windows logs</span>
      </div>
      <div className="section-body">
        {sources.map((source) => (
          <div key={source.id} className="source-tile">
            <div className="source-icon" aria-hidden="true">
              {source.id === 'application' ? (
                <ApplicationLogIcon />
              ) : (
                <SystemLogIcon />
              )}
            </div>
            <div className="source-copy">
              <span className="source-name">{source.name}</span>
              <span className="source-state">{source.stateLabel}</span>
            </div>
            <span
              className={`connection-dot ${
                source.state === 'connected' ? 'connected' : ''
              }`}
              aria-label={`${source.name}: ${source.stateLabel}`}
            />
          </div>
        ))}
      </div>
    </article>
  );
};
