import React from 'react';
import { AiActivityIcon } from '../Icons';
import { InvestigationActivityItem } from '../../types/monitoring';

interface InvestigationActivityProps {
  activities: InvestigationActivityItem[];
  onSelectActivity?: (activity: InvestigationActivityItem) => void;
}

export const InvestigationActivity: React.FC<InvestigationActivityProps> = ({
  activities,
  onSelectActivity,
}) => {
  return (
    <article className="section-card activity-card">
      <div className="section-head">
        <h2 className="section-title">Investigation activity</h2>
        <span className="section-kicker">AI analysis</span>
      </div>
      {activities.length === 0 ? (
        <div className="activity-empty">
          <div className="empty-icon" aria-hidden="true">
            <AiActivityIcon />
          </div>
          <div>
            <p className="empty-title">No investigations yet</p>
            <p className="empty-description">
              AI investigation progress and completed reports will appear here
              after incidents are detected.
            </p>
          </div>
        </div>
      ) : (
        <div className="section-body">
          <div className="activity-list">
            {activities.map((act) => (
              <div
                key={act.id}
                className={`activity-item status-${act.status}`}
                onClick={() => onSelectActivity?.(act)}
                role="button"
                tabIndex={0}
              >
                <div className="activity-item-icon">
                  <span
                    className={`activity-status-dot ${
                      act.status === 'completed'
                        ? 'completed'
                        : act.status === 'failed'
                        ? 'failed'
                        : 'pending'
                    }`}
                  />
                </div>
                <div className="activity-item-content">
                  <div className="activity-item-header">
                    <span className="activity-item-title">{act.title}</span>
                    <span className={`badge ai-status-${act.status}`}>
                      {act.statusLabel}
                    </span>
                    <span className="activity-item-time">
                      {new Date(act.timestamp).toLocaleTimeString([], {
                        hour: '2-digit',
                        minute: '2-digit',
                      })}
                    </span>
                  </div>
                  {act.detail && (
                    <p className="activity-item-detail">{act.detail}</p>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </article>
  );
};
