import React from 'react';

interface OverviewHeaderProps {
  isConnected: boolean;
  statusLabel: string;
}

export const OverviewHeader: React.FC<OverviewHeaderProps> = ({
  isConnected,
  statusLabel,
}) => {
  return (
    <>
      <header className="main-top">
        <div className="breadcrumb">
          Workspace <span aria-hidden="true">/</span> Overview
        </div>
        <div
          className={`connection-status ${isConnected ? 'connected' : ''}`}
          role="status"
          aria-live="polite"
        >
          <span className="dot" aria-hidden="true" />
          <span>{statusLabel}</span>
        </div>
      </header>

      <section aria-labelledby="page-title">
        <h1 className="page-heading" id="page-title">
          Overview
        </h1>
        <p className="page-description">
          Your computer's health, all in one place.
        </p>
      </section>
    </>
  );
};
