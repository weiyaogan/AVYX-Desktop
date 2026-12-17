import React from 'react';
import {
  EmptyDocIcon,
  BulbIcon,
  CausesIcon,
  EvidenceIcon,
  FixesIcon,
  CautionShieldIcon,
} from '../Icons';
import { InvestigationReport, IncidentRecord } from '../../types/incidents';

interface InvestigationPageProps {
  currentReport?: InvestigationReport | null;
  incidents?: IncidentRecord[];
  selectedIncidentId?: string | null;
  onSelectIncidentId?: (id: string) => void;
  onTriggerInvestigation?: (incidentId: string) => Promise<void> | void;
  onCancelInvestigation?: (incidentId: string) => Promise<void> | void;
  isLoading?: boolean;
}

// Clean text from malformed markdown fences, excessive quotes, and unescaped sequences
function formatDisplayContent(text?: string | null): string {
  if (!text) return '';
  return text
    .replace(/^```[a-z]*\s*/i, '')
    .replace(/\s*```$/, '')
    // Unescape double backslash first, so \\n and \\" are not mangled
    .replace(/\\\\/g, '\\')
    .replace(/\\n/g, ' ')
    .replace(/\\"/g, '"')
    .trim();
}

export const InvestigationPage: React.FC<InvestigationPageProps> = ({
  currentReport = null,
  incidents = [],
  selectedIncidentId,
  onSelectIncidentId,
  onTriggerInvestigation,
  onCancelInvestigation,
  isLoading = false,
}) => {
  const [isTriggering, setIsTriggering] = React.useState(false);
  const activeIncident = selectedIncidentId
    ? incidents.find((i) => i.id === selectedIncidentId)
    : incidents.find((i) => i.id === currentReport?.incidentId);

  const isFailed = currentReport?.queueStatus === 'failed';
  const isCompleted = currentReport?.queueStatus === 'completed';
  const isPendingKey = currentReport?.queueStatus === 'pending_key';
  const isInProgress = currentReport?.queueStatus === 'in_progress';
  const isNotQueued = currentReport?.queueStatus === 'not_queued';
  const isPending = currentReport?.queueStatus === 'pending';
  const isCancelled = currentReport?.queueStatus === 'cancelled';

  const handleTrigger = async () => {
    const id = selectedIncidentId || currentReport?.incidentId;
    if (!id || !onTriggerInvestigation) return;
    setIsTriggering(true);
    try {
      await onTriggerInvestigation(id);
    } finally {
      setIsTriggering(false);
    }
  };

  const handleCancel = async () => {
    const id = selectedIncidentId || currentReport?.incidentId;
    if (!id || !onCancelInvestigation) return;
    setIsTriggering(true);
    try {
      await onCancelInvestigation(id);
    } finally {
      setIsTriggering(false);
    }
  };

  // Render recommended fixes section separately to avoid nested ternary complexity
  const renderRecommendedFixes = () => {
    if (!currentReport) return null;
    const disposition = currentReport.recommendationDisposition || 'more_information_required';
    if (currentReport.recommendedFixes.length > 0) {
      return (
        <ol className="fixes-list">
          {currentReport.recommendedFixes.map((fix, i) => (
            <li key={i}>
              <strong>Step {fix.step}: {formatDisplayContent(fix.title)}</strong>
              <br />
              {formatDisplayContent(fix.instruction)}
              {fix.rollback_steps && (
                <>
                  <br />
                  <em>Rollback: {formatDisplayContent(fix.rollback_steps)}</em>
                </>
              )}
              <div className="fix-meta">
                <span className={`risk-badge risk-${fix.risk_level}`}>{fix.risk_level}</span>
                {fix.requires_admin && <span className="admin-badge">Admin required</span>}
              </div>
            </li>
          ))}
        </ol>
      );
    } else {
      // Show disposition-specific message based on recommendation_disposition
      switch (disposition) {
        case 'no_action_required':
          return (
            <div className="section-placeholder no-action-required">
              <span className="placeholder-icon" aria-hidden="true">✓</span>
              <span className="placeholder-text">
                No action required. This incident does not require remediation based on the available evidence.
              </span>
            </div>
          );
        case 'monitor_only':
          return (
            <div className="section-placeholder monitor-only">
              <span className="placeholder-icon" aria-hidden="true">👁</span>
              <span className="placeholder-text">
                Monitoring recommended. No immediate action required, but observe for recurrence or related events.
              </span>
            </div>
          );
        case 'more_information_required':
          return (
            <div className="section-placeholder more-info-required">
              <span className="placeholder-icon" aria-hidden="true">?</span>
              <span className="placeholder-text">
                More information needed. The AI could not determine a definitive root cause or recommendation with the available evidence.
              </span>
            </div>
          );
        case 'action_required':
        default:
          // If action_required but no fixes (should not happen with valid data)
          return (
            <div className="section-placeholder action-required">
              <span className="placeholder-icon" aria-hidden="true">!</span>
              <span className="placeholder-text">
                Action required but no specific recommendations available. Review the investigation details.
              </span>
            </div>
          );
      }
    }
    return null;
  };

  return (
    <main className="main">
      <section className="page-view" aria-labelledby="investigation-title">
        <header className="page-top">
          <div>
            <div className="eyebrow">WORKSPACE / AI ANALYSIS</div>
            <h1 id="investigation-title">Investigation</h1>
            <p className="page-description">
              Understand what may have caused an incident, what evidence supports the analysis, and what you can do next.
            </p>
          </div>
          <div className="status-chip">
            <span
              className={`tiny-dot ${
                isCompleted ? 'connected' : isFailed ? 'failed' : isInProgress ? 'in_progress' : ''
              }`}
            />
            {isCompleted
              ? 'Investigation completed'
              : isFailed
              ? 'Investigation failed'
              : isCancelled
              ? 'Investigation cancelled'
              : isPendingKey
              ? 'API key required'
              : isInProgress
              ? 'Analysis in progress'
              : isNotQueued
              ? 'Eligible on demand (Warning)'
              : isPending
              ? 'Queued for investigation'
              : currentReport
              ? currentReport.status
              : 'Waiting for an incident'}
          </div>
        </header>

        <div className="investigation-toolbar">
          <div>
            <div className="selection-label">Incident being investigated</div>
            {incidents.length > 0 ? (
              <select
                className="incident-select-control"
                value={selectedIncidentId || (currentReport ? currentReport.incidentId : incidents[0].id)}
                onChange={(e) => onSelectIncidentId?.(e.target.value)}
                aria-label="Select incident to investigate"
              >
                {incidents.map((inc) => (
                  <option key={inc.id} value={inc.id}>
                    {inc.eventName} ({inc.severity.toUpperCase()})
                  </option>
                ))}
              </select>
            ) : (
              <div className="select-mock">
                <span>No incidents available yet</span>
              </div>
            )}
          </div>
          <div className="waiting-chip">
            <span
              className={`tiny-dot ${
                isCompleted ? 'connected' : isFailed ? 'failed' : isInProgress ? 'in_progress' : ''
              }`}
            />
            {isCompleted
              ? 'Analysis report active'
              : isFailed
              ? 'Investigation error logged'
              : isCancelled
              ? 'Investigation cancelled'
              : isPendingKey
              ? 'Awaiting AI API key'
              : isInProgress
              ? 'AI analysis running'
              : isNotQueued
              ? 'Not queued (Warning event)'
              : isPending
              ? 'Queued for analysis'
              : currentReport
              ? 'Incident selected'
              : 'No investigation selected'}
          </div>
        </div>

        <section className="report-hero">
          <div className="report-copy">
            <div className="report-kicker">AI INVESTIGATION REPORT</div>
            <h2>Make sense of every incident.</h2>
            <p>
              AVYX examines Windows event evidence and presents possible causes, confidence levels, supporting details, and recommended next steps using automated AI diagnostics.
            </p>
          </div>
          <svg className="report-art" viewBox="0 0 280 220" aria-hidden="true">
            <circle cx="166" cy="112" r="90" />
            <circle cx="166" cy="112" r="70" />
            <circle cx="166" cy="112" r="50" />
            <circle cx="166" cy="112" r="30" />
            <circle className="core" cx="166" cy="112" r="7" />
            <path d="M178 12 223 57M24 177h45M215 185h42" />
          </svg>
        </section>

        <div className="report-grid">
          <section className="report-card" aria-label="Original incident details">
            <div className="report-card-head">
              <h3>Original incident</h3>
              <span>WINDOWS EVENT</span>
            </div>
            <div className="report-card-body">
                  {currentReport ? (
                    <div className="original-incident-content">
                      <h4 className="original-incident-title">
                        {currentReport.incidentTitle || activeIncident?.eventName || currentReport.incidentId || 'Unknown Incident'}
                      </h4>
                      <div className="detail-fields">
                        <div className="field">
                          <label>Event source</label>
                          <span>{currentReport.source}</span>
                        </div>
                        <div className="field">
                          <label>Event ID</label>
                          <span>{currentReport.eventId}</span>
                        </div>
                        <div className="field">
                          <label>Severity</label>
                          <span>
                            <span className={`badge severity-${currentReport.severity.toLowerCase()}`}>
                              {currentReport.severity.toUpperCase()}
                            </span>
                          </span>
                        </div>
                        <div className="field">
                          <label>Recorded time</label>
                          <span>
                            {new Date(currentReport.recordedTime).toLocaleString()}
                          </span>
                        </div>
                      </div>
                      {currentReport.summary && (
                        <div className="detail-section" style={{ marginTop: '12px' }}>
                          <span className="section-label">Captured Summary</span>
                          <div className="detail-message-box">
                            {currentReport.summary}
                          </div>
                        </div>
                      )}
                      <div className="detail-section" style={{ marginTop: '8px' }}>
                        <span className="section-label">Incident UID</span>
                        <code className="detail-code">{currentReport.incidentId}</code>
                      </div>
                    </div>
                  ) : (
                    <>
                      <div className="no-selection">
                        <div className="empty-icon" aria-hidden="true">
                          <EmptyDocIcon />
                        </div>
                        <div>
                          <strong>No incident selected</strong>
                          <p>The original Windows event and its details will be shown here.</p>
                        </div>
                      </div>
                      <div className="detail-fields">
                        <div className="field">
                          <label>Event source</label>
                          <span>—</span>
                        </div>
                        <div className="field">
                          <label>Event ID</label>
                          <span>—</span>
                        </div>
                        <div className="field">
                          <label>Severity</label>
                          <span>—</span>
                        </div>
                        <div className="field">
                          <label>Recorded time</label>
                          <span>—</span>
                        </div>
                      </div>
                    </>
                  )}
            </div>
          </section>

          <section className="report-card" aria-label="AI assessment status">
            <div className="report-card-head">
              <h3>AI assessment</h3>
              <span>ANALYSIS STATUS</span>
            </div>
            <div className="report-card-body">
              {currentReport ? (
                <div className="assessment-content">
                  {isCompleted ? (
                    <div className="assessment-status-box completed">
                      <div className="assessment-status-title">
                        Investigation Completed
                      </div>
                      <div className="detail-fields" style={{ marginTop: '10px', marginBottom: '8px' }}>
                        <div className="field">
                          <label>AI Confidence</label>
                          <span>
                            <span className="badge ai-status-completed">
                              {(currentReport.confidenceLevel || 'HIGH').toUpperCase()}
                            </span>
                          </span>
                        </div>
                        <div className="field">
                          <label>Analysis Status</label>
                          <span className="status-completed-text">
                            Completed
                          </span>
                        </div>
                      </div>
                      <p className="assessment-guidance">
                        Diagnostic report successfully formulated and stored in local database.
                      </p>
                    </div>
                  ) : isFailed ? (
                    <div className="assessment-status-box failed">
                      <div className="assessment-status-title">
                        AI Investigation Request Failed
                      </div>
                      <div className="assessment-error-detail">
                        {currentReport.lastError || 'HTTP request error during AI analysis'}
                      </div>
                      <p className="assessment-guidance">
                        The incident was successfully captured and logged by AVYX. However, the AI investigation request encountered an error. Verify your network connection and API key configuration.
                      </p>
                      <div className="status-action-row" style={{ marginTop: '12px' }}>
                        <button
                          type="button"
                          className="btn-trigger-ai btn-retry"
                          onClick={handleTrigger}
                          disabled={isTriggering}
                        >
                          {isTriggering ? 'Re-queuing...' : 'Retry AI Investigation →'}
                        </button>
                      </div>
                    </div>
                  ) : isPendingKey ? (
                    <div className="assessment-status-box pending">
                      <div className="assessment-status-title">
                        API Key Required
                      </div>
                      <p className="assessment-guidance">
                        {currentReport.lastError ||
                          'Configure an NVIDIA API key via Settings or the NVIDIA_API_KEY environment variable, then retry below to queue the investigation.'}
                      </p>
                      <div className="status-action-row" style={{ marginTop: '12px' }}>
                        <button
                          type="button"
                          className="btn-trigger-ai btn-retry"
                          onClick={handleTrigger}
                          disabled={isTriggering}
                        >
                          {isTriggering ? 'Re-queuing...' : 'Retry AI Investigation →'}
                        </button>
                      </div>
                    </div>
                  ) : isInProgress ? (
                    <div className="assessment-status-box in_progress">
                      <div className="assessment-status-title">
                        AI Analysis In Progress
                      </div>
                      <p className="assessment-guidance">
                        Evaluating event parameters and formulating diagnostic recommendations.
                      </p>
                      <div className="status-action-row" style={{ marginTop: '12px' }}>
                        <button
                          type="button"
                          className="btn-trigger-ai btn-cancel"
                          onClick={handleCancel}
                          disabled={isTriggering}
                        >
                          {isTriggering ? 'Cancelling...' : 'Stop Investigation'}
                        </button>
                      </div>
                    </div>
                  ) : isCancelled ? (
                    <div className="assessment-status-box cancelled">
                      <div className="assessment-status-title">
                        Investigation Cancelled
                      </div>
                      <p className="assessment-guidance">
                        The investigation was cancelled. No report was generated.
                      </p>
                    </div>
                  ) : isNotQueued ? (
                    <div className="assessment-status-box not_queued">
                      <div className="assessment-status-title">
                        Investigation Not Queued (Warning Event)
                      </div>
                      <p className="assessment-guidance">
                        Warning-level events are recorded in local history but are not automatically queued for AI investigation to conserve API quota and prioritize critical errors. You can run an on-demand AI investigation at any time.
                      </p>
                      <div className="status-action-row" style={{ marginTop: '12px' }}>
                        <button
                          type="button"
                          className="btn-trigger-ai"
                          onClick={handleTrigger}
                          disabled={isTriggering}
                        >
                          {isTriggering ? 'Queuing Investigation...' : 'Run AI Investigation →'}
                        </button>
                      </div>
                    </div>
                  ) : (
                    <div className="assessment-status-box pending">
                      <div className="assessment-status-title">
                        Queued for Analysis
                      </div>
                      <p className="assessment-guidance">
                        This incident is enqueued in SQLite and awaiting processing by the AI queue worker.
                      </p>
                    </div>
                  )}
                </div>
              ) : (
                <div className="analysis-state">
                  <div className="empty-icon" aria-hidden="true">
                    <BulbIcon />
                  </div>
                  <strong>{isLoading ? 'Loading investigation...' : 'AI analysis hasn\'t started'}</strong>
                  <p>
                    {isLoading
                      ? 'Fetching investigation report...'
                      : 'Once an incident is available, AVYX will queue it for investigation and show the resulting report here.'}
                  </p>
                </div>
              )}
            </div>
          </section>
        </div>

        <div className="report-sections">
          <section className="report-section-card" aria-label="Possible causes">
            <div className="section-heading">
              <span className="mini-icon" aria-hidden="true">
                <CausesIcon />
              </span>
              Possible causes
            </div>
            {currentReport && currentReport.possibleCauses.length > 0 ? (
              <div style={{ marginTop: '14px' }}>
                {currentReport.possibleCauses.map((c, i) => (
                  <div key={i} className="cause-item">
                    <span className="cause-title">{formatDisplayContent(c.title)}</span>
                    <span className="badge ai-status-completed cause-badge">{formatDisplayContent(c.likelihood)}</span>
                  </div>
                ))}
              </div>
            ) : (
              <div className="section-placeholder">
                {isFailed
                  ? 'AI analysis could not complete. Address the API error above to generate possible causes.'
                  : 'Potential explanations and confidence levels will appear here after AI analysis.'}
              </div>
            )}
          </section>

          <section className="report-section-card" aria-label="Supporting evidence">
            <div className="section-heading">
              <span className="mini-icon" aria-hidden="true">
                <EvidenceIcon />
              </span>
              Supporting evidence
            </div>
            {currentReport && currentReport.evidence.length > 0 ? (
              <ul className="evidence-list">
                {currentReport.evidence.map((ev, i) => (
                  <li key={i}>{formatDisplayContent(ev)}</li>
                ))}
              </ul>
            ) : (
              <div className="section-placeholder">
                {isFailed
                  ? 'Evidence analysis unavailable due to API request failure.'
                  : 'Relevant event details and evidence used by the AI will be listed here.'}
              </div>
            )}
          </section>

          <section className="report-section-card" aria-label="Recommended fixes">
            <div className="section-heading">
              <span className="mini-icon" aria-hidden="true">
                <FixesIcon />
              </span>
              Recommended fixes
            </div>
            {currentReport ? (
              <>
                {renderRecommendedFixes()}
                {currentReport.recommendedFixes.length === 0 &&
                  !currentReport.recommendationDisposition && (
                    <div className="section-placeholder">
                      {isFailed
                        ? 'Fix recommendations unavailable due to API request failure.'
                        : 'Practical recommendations will appear here after AI analysis completes.'}
                    </div>
                  )}
              </>
            ) : (
              <div className="section-placeholder">
                {isFailed
                  ? 'Fix recommendations unavailable due to API request failure.'
                  : 'Practical recommendations will appear here after AI analysis completes.'}
              </div>
            )}
          </section>
        </div>

        <div className="recommendation-note">
          <CautionShieldIcon aria-hidden="true" />
          <span>
            AI findings are explanations and recommendations, not guaranteed diagnoses. AVYX never makes system changes or applies repairs automatically.
          </span>
        </div>
      </section>
    </main>
  );
};
