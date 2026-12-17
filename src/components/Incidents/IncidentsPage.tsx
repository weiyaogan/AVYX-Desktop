import React, { useState, useEffect } from 'react';
import { SearchIcon, EmptyDocIcon, SelectIncidentIcon, ClockWaitIcon } from '../Icons';
import { SeverityFilter, IncidentRecord } from '../../types/incidents';

interface IncidentsPageProps {
  incidents?: IncidentRecord[];
  isMonitoringConnected?: boolean;
  selectedIncidentId?: string | null;
  onSelectIncidentId?: (id: string) => void;
  onNavigateToInvestigation?: (id: string) => void;
  onTriggerInvestigation?: (id: string) => Promise<void> | void;
}

export const IncidentsPage: React.FC<IncidentsPageProps> = ({
  incidents = [],
  isMonitoringConnected = false,
  selectedIncidentId,
  onSelectIncidentId,
  onNavigateToInvestigation,
  onTriggerInvestigation,
}) => {
  const [searchQuery, setSearchQuery] = useState('');
  const [debouncedSearchQuery, setDebouncedSearchQuery] = useState('');
  const [selectedFilter, setSelectedFilter] = useState<SeverityFilter>('all');
  const [localSelectedId, setLocalSelectedId] = useState<string | null>(null);

  // Debounce search input to avoid re-rendering on every keystroke
  useEffect(() => {
    const timeoutId = setTimeout(() => setDebouncedSearchQuery(searchQuery), 300);
    return () => clearTimeout(timeoutId);
  }, [searchQuery]);

  // Filter logic
  const filteredIncidents = incidents
    .filter((incident) => {
      if (selectedFilter === 'critical' && incident.severity !== 'critical') return false;
      if (selectedFilter === 'errors' && incident.severity !== 'error') return false;
      if (selectedFilter === 'warnings' && incident.severity !== 'warning') return false;
      if (debouncedSearchQuery.trim()) {
        const q = debouncedSearchQuery.toLowerCase();
        const matchName = incident.eventName.toLowerCase().includes(q);
        const matchSource = incident.source.toLowerCase().includes(q);
        const matchId = incident.eventId ? incident.eventId.toString().includes(q) : false;
        return matchName || matchSource || matchId;
      }
      return true;
    })
    // Sort newest first by detectedAt
    .sort((a, b) => new Date(b.detectedAt).getTime() - new Date(a.detectedAt).getTime());

  const activeId = selectedIncidentId ?? localSelectedId ?? null;
  const selectedIncident = incidents.find((i) => i.id === activeId);

  const handleSelect = (incident: IncidentRecord) => {
    setLocalSelectedId(incident.id);
    onSelectIncidentId?.(incident.id);
  };

  return (
    <main className="main">
      <section className="page-view" aria-labelledby="incidents-title">
        <header className="page-top">
          <div>
            <div className="eyebrow">WORKSPACE / EVENT HISTORY</div>
            <h1 id="incidents-title">Incidents</h1>
            <p className="page-description">
              Review significant events captured from your Windows Application and System logs.
            </p>
          </div>
          <div className="status-chip">
            <span className={`tiny-dot ${isMonitoringConnected ? 'connected' : ''}`} />
            {isMonitoringConnected ? 'Monitoring active' : "Monitoring hasn't started"}
          </div>
        </header>

        <div className="toolbar">
          <label className="search" htmlFor="incident-search">
            <SearchIcon aria-hidden="true" />
            <input
              id="incident-search"
              type="search"
              placeholder="Search event, source, or event ID…"
              aria-label="Search incidents"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
            />
          </label>
          <div className="filter-wrap">
            <span className="filter-label">Severity</span>
            <div className="filters" role="group" aria-label="Filter incidents by severity">
              <button
                type="button"
                className={selectedFilter === 'all' ? 'active' : ''}
                onClick={() => setSelectedFilter('all')}
              >
                All
              </button>
              <button
                type="button"
                className={selectedFilter === 'critical' ? 'active' : ''}
                onClick={() => setSelectedFilter('critical')}
              >
                Critical
              </button>
              <button
                type="button"
                className={selectedFilter === 'errors' ? 'active' : ''}
                onClick={() => setSelectedFilter('errors')}
              >
                Errors
              </button>
              <button
                type="button"
                className={selectedFilter === 'warnings' ? 'active' : ''}
                onClick={() => setSelectedFilter('warnings')}
              >
                Warnings
              </button>
            </div>
          </div>
        </div>

        <div className="incidents-grid">
          <section className="panel" aria-label="Detected events list">
            <div className="panel-head">
              <div className="panel-title">Detected events</div>
              <div className="panel-meta">WINDOWS EVENT LOGS ({filteredIncidents.length})</div>
            </div>
            <div className="table-head">
              <span>Severity</span>
              <span>Event</span>
              <span>Source</span>
              <span>Detected</span>
              <span>Status</span>
            </div>

            {filteredIncidents.length === 0 ? (
              <div className="empty-list">
                <div className="empty-icon" aria-hidden="true">
                  <EmptyDocIcon />
                </div>
                <div className="empty-title">No incidents recorded</div>
                <p className="empty-copy">
                  When AVYX detects a significant Windows event, it will appear here. You can then open an incident to review its details.
                </p>
                <div className="empty-hint">
                  <ClockWaitIcon aria-hidden="true" />
                  <span>Waiting for Windows event data</span>
                </div>
              </div>
            ) : (
              <div className="incident-rows">
                {filteredIncidents.map((incident) => {
                  const isSelected = selectedIncident?.id === incident.id;
                  return (
                    <div
                      key={incident.id}
                      className={`incident-row ${isSelected ? 'selected' : ''}`}
                      onClick={() => handleSelect(incident)}
                      role="button"
                      tabIndex={0}
                    >
                      <div className="col-severity">
                        <span className={`badge severity-${incident.severity}`}>
                          {incident.severity.toUpperCase()}
                        </span>
                      </div>
                      <div className="col-event" title={incident.eventName}>
                        <span className="event-name" title={incident.eventName}>
                          {incident.eventName}
                        </span>
                      </div>
                      <div className="col-source" title={incident.source}>
                        <span className="source-name" title={incident.source}>
                          {incident.source}
                        </span>
                      </div>
                      <div className="col-time" title={new Date(incident.detectedAt).toLocaleString()}>
                        <span>
                          {new Date(incident.detectedAt).toLocaleTimeString([], {
                            hour: '2-digit',
                            minute: '2-digit',
                            second: '2-digit',
                          })}
                        </span>
                      </div>
                      <div className="col-status">
                        <span className={`status-pill status-${incident.status}`}>
                          {incident.status}
                        </span>
                      </div>
                    </div>
                  );
                })}
              </div>
            )}
          </section>

          <section className="panel" aria-label="Incident details view">
            <div className="panel-head">
              <div className="panel-title">Incident details</div>
              <div className="panel-meta">
                {selectedIncident ? 'ACTIVE SELECTION' : 'SELECT AN EVENT'}
              </div>
            </div>

            {selectedIncident ? (
              <div className="detail-content">
                <div className="detail-hero">
                  <div className="detail-severity-line">
                    <span className={`badge severity-${selectedIncident.severity}`}>
                      {selectedIncident.severity.toUpperCase()}
                    </span>
                    <span className="detail-status-pill">
                      {selectedIncident.status.toUpperCase()}
                    </span>
                  </div>
                  <h3 className="detail-title" title={selectedIncident.eventName}>
                    {selectedIncident.eventName}
                  </h3>
                </div>

                <div className="detail-meta-grid">
                  <div className="detail-meta-item">
                    <span className="meta-label">Event Source</span>
                    <span className="meta-value">{selectedIncident.source}</span>
                  </div>
                  <div className="detail-meta-item">
                    <span className="meta-label">Event ID</span>
                    <span className="meta-value">{selectedIncident.eventId ?? '—'}</span>
                  </div>
                  <div className="detail-meta-item">
                    <span className="meta-label">Detected Time</span>
                    <span className="meta-value">
                      {new Date(selectedIncident.detectedAt).toLocaleString()}
                    </span>
                  </div>
                  <div className="detail-meta-item">
                    <span className="meta-label">AI Status</span>
                    <span className={`meta-value ai-status-${selectedIncident.investigationStatus ?? 'pending'}`}>
                      {selectedIncident.investigationStatus === 'not_queued'
                        ? 'ON DEMAND'
                        : selectedIncident.investigationStatus === 'in_progress'
                        ? 'IN PROGRESS'
                        : selectedIncident.investigationStatus === 'completed'
                        ? 'INVESTIGATED'
                        : selectedIncident.investigationStatus === 'failed'
                        ? 'FAILED'
                        : selectedIncident.investigationStatus === 'pending_key'
                        ? 'KEY REQUIRED'
                        : (selectedIncident.investigationStatus ?? 'PENDING').toUpperCase()}
                    </span>
                  </div>
                </div>

                {selectedIncident.description && (
                  <div className="detail-section">
                    <span className="section-label">Event Description</span>
                    <div className="detail-message-box">
                      {selectedIncident.description}
                    </div>
                  </div>
                )}

                <div className="detail-section">
                  <span className="section-label">Incident UID</span>
                  <code className="detail-code">{selectedIncident.id}</code>
                </div>

                <div className="detail-actions">
                  {selectedIncident.investigationStatus === 'not_queued' && (
                    <button
                      type="button"
                      className="btn-trigger-ai-panel"
                      onClick={() => onTriggerInvestigation?.(selectedIncident.id)}
                    >
                      Run AI Investigation
                    </button>
                  )}
                  {selectedIncident.investigationStatus === 'failed' && (
                    <button
                      type="button"
                      className="btn-trigger-ai-panel btn-retry"
                      onClick={() => onTriggerInvestigation?.(selectedIncident.id)}
                    >
                      Retry AI Investigation
                    </button>
                  )}
                  <button
                    type="button"
                    className="btn-investigate"
                    onClick={() => onNavigateToInvestigation?.(selectedIncident.id)}
                  >
                    View AI Investigation →
                  </button>
                </div>
              </div>
            ) : (
              <div className="detail-empty">
                <div className="empty-icon" aria-hidden="true">
                  <SelectIncidentIcon />
                </div>
                <div className="empty-title">No incident selected</div>
                <p className="empty-copy">
                  Select an event from the incident list to inspect its Windows log details and investigation status.
                </p>
                <div className="detail-placeholder">
                  <div className="placeholder-line">
                    <span>Event source</span>
                    <strong>—</strong>
                  </div>
                  <div className="placeholder-line">
                    <span>Severity</span>
                    <strong>—</strong>
                  </div>
                  <div className="placeholder-line">
                    <span>Event ID</span>
                    <strong>—</strong>
                  </div>
                  <div className="placeholder-line">
                    <span>Status</span>
                    <strong>—</strong>
                  </div>
                </div>
              </div>
            )}
          </section>
        </div>
      </section>
    </main>
  );
};
