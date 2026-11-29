import React, { ReactNode } from 'react';
import { Sidebar } from './Sidebar';
import { LogSourceStatus } from '../types/monitoring';

interface AppLayoutProps {
  currentTab: 'overview' | 'incidents' | 'investigation';
  onTabChange?: (tab: 'overview' | 'incidents' | 'investigation') => void;
  sources: LogSourceStatus[];
  children: ReactNode;
}

export const AppLayout: React.FC<AppLayoutProps> = ({
  currentTab,
  onTabChange,
  sources,
  children,
}) => {
  return (
    <div className="app-frame" role="application" aria-label="AVYX Computer Health Investigator">
      <Sidebar
        currentTab={currentTab}
        onTabChange={onTabChange}
        sources={sources}
      />
      {children}
    </div>
  );
};
