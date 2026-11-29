import React from 'react';
import { ApplicationLogIcon, SystemLogIcon } from '../Icons';

interface MonitoringHeroProps {
  isConnected: boolean;
}

export const MonitoringHero: React.FC<MonitoringHeroProps> = ({ isConnected }) => {
  return (
    <section className="hero" aria-label="Monitoring status">
      <div className="hero-copy">
        <p className="hero-eyebrow">Windows event monitoring</p>
        <h2 className="hero-title">
          {isConnected ? 'Monitoring active' : "Monitoring hasn't started"}
        </h2>
        <p className="hero-description">
          AVYX will watch the Windows Application and System event logs for
          significant errors once the monitoring engine is connected.
        </p>
        <div className="hero-foot">
          <span className="hero-source">
            <ApplicationLogIcon aria-hidden="true" />
            <span>Application log</span>
          </span>
          <span className="hero-source">
            <SystemLogIcon aria-hidden="true" />
            <span>System log</span>
          </span>
        </div>
      </div>

      <div className="hero-art" aria-hidden="true">
        <div className="radar-ring" />
        <div className="radar-ring" />
        <div className="radar-ring" />
        <div className="radar-sweep" />
        <div className="radar-core" />
      </div>
    </section>
  );
};
