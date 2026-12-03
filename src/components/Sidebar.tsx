import React from 'react';
import {
  BrandMarkIcon,
  OverviewIcon,
  IncidentsIcon,
  InvestigationIcon,
  ApplicationLogIcon,
  SystemLogIcon,
  ShieldCheckIcon,
  SettingsIcon,
} from './Icons';
import { LogSourceStatus } from '../types/monitoring';

interface SidebarProps {
  currentTab: string;
  onTabChange?: (tab: 'overview' | 'incidents' | 'investigation' | 'settings') => void;
  sources: LogSourceStatus[];
}

export const Sidebar: React.FC<SidebarProps> = ({ currentTab, onTabChange, sources }) => {
  return (
    <aside className="sidebar" aria-label="Application sidebar">
      <div className="brand">
        <div className="brand-mark" aria-hidden="true">
          <BrandMarkIcon />
        </div>
        <div>
          <h1 className="brand-name">AVYX</h1>
          <p className="brand-sub">Computer health investigator</p>
        </div>
      </div>

      <div>
        <p className="side-group-label">Workspace</p>
        <nav className="nav" aria-label="Main navigation">
          <button
            className={`nav-item ${currentTab === 'overview' ? 'active' : ''}`}
            type="button"
            aria-current={currentTab === 'overview' ? 'page' : undefined}
            onClick={() => onTabChange?.('overview')}
          >
            <OverviewIcon />
            <span>Overview</span>
          </button>
          <button
            className={`nav-item ${currentTab === 'incidents' ? 'active' : ''}`}
            type="button"
            aria-current={currentTab === 'incidents' ? 'page' : undefined}
            onClick={() => onTabChange?.('incidents')}
          >
            <IncidentsIcon />
            <span>Incidents</span>
          </button>
          <button
            className={`nav-item ${currentTab === 'investigation' ? 'active' : ''}`}
            type="button"
            aria-current={currentTab === 'investigation' ? 'page' : undefined}
            onClick={() => onTabChange?.('investigation')}
          >
            <InvestigationIcon />
            <span>Investigation</span>
          </button>
          <button
            className={`nav-item ${currentTab === 'settings' ? 'active' : ''}`}
            type="button"
            aria-current={currentTab === 'settings' ? 'page' : undefined}
            onClick={() => onTabChange?.('settings')}
          >
            <SettingsIcon />
            <span>Settings</span>
          </button>
        </nav>
      </div>

      <div className="side-spacer" />

      <section className="source-panel" aria-label="Event sources">
        <div className="source-panel-head">
          <span>Event sources</span>
          <span className="connection-dot" aria-label="Not connected" />
        </div>
        <div className="source-list">
          {sources.map((source) => (
            <div key={source.id} className="source-row">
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
      </section>

      <div className="side-footer">
        <ShieldCheckIcon />
        <span>Local-first monitoring</span>
      </div>
    </aside>
  );
};
