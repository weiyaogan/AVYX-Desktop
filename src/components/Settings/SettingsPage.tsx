import React, { useState, useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { SettingsIcon, ShieldCheckIcon, AiSparkIcon } from '../Icons';

interface ApiKeyStatus {
  has_key: boolean;
  source: string;
}

interface SetApiKeyResponse {
  success: boolean;
  message: string;
}

interface TestApiKeyResponse {
  success: boolean;
  message: string;
}

interface AutoInvestigateStatus {
  enabled: boolean;
}

interface SetAutoInvestigateResponse {
  success: boolean;
  message: string;
}

interface CloudAiConsentStatus {
  enabled: boolean;
}

interface SetCloudAiConsentResponse {
  success: boolean;
  message: string;
}

export const SettingsPage: React.FC = () => {
  const [apiKeyStatus, setApiKeyStatus] = useState<ApiKeyStatus>({ has_key: false, source: 'none' });
  const [apiKey, setApiKey] = useState('');
  const [isSaving, setIsSaving] = useState(false);
  const [isTesting, setIsTesting] = useState(false);
  const [saveMessage, setSaveMessage] = useState<{ type: 'success' | 'error'; text: string } | null>(null);
  const [testMessage, setTestMessage] = useState<{ type: 'success' | 'error'; text: string } | null>(null);
  const [showKey, setShowKey] = useState(false);
  const [currentModel, setCurrentModel] = useState('nvidia/nemotron-3.5-lightning-30b-a3b');
  const [autoInvestigateEnabled, setAutoInvestigateEnabled] = useState(true);
  const [isSavingAuto, setIsSavingAuto] = useState(false);
  const [autoSaveMessage, setAutoSaveMessage] = useState<{ type: 'success' | 'error'; text: string } | null>(null);
  // Cloud AI consent defaults to false so a fresh installation is visibly
  // disabled. The backend fails closed, so an unreadable value stays disabled.
  const [cloudAiConsent, setCloudAiConsent] = useState(false);
  const [isSavingConsent, setIsSavingConsent] = useState(false);
  const [consentSaveMessage, setConsentSaveMessage] = useState<{ type: 'success' | 'error'; text: string } | null>(null);

  const fetchStatus = useCallback(async () => {
    try {
      const status = await invoke<ApiKeyStatus>('get_nvidia_api_key_status');
      setApiKeyStatus(status);
    } catch (err) {
      console.warn('Failed to fetch API key status:', err);
    }
  }, []);

  const fetchModel = useCallback(async () => {
    try {
      const model = await invoke<string>('get_nvidia_model');
      setCurrentModel(model);
    } catch (err) {
      console.warn('Failed to fetch model:', err);
    }
  }, []);

  const fetchAutoInvestigate = useCallback(async () => {
    try {
      const status = await invoke<AutoInvestigateStatus>('get_auto_investigate');
      setAutoInvestigateEnabled(status.enabled);
    } catch (err) {
      console.warn('Failed to fetch auto investigate status:', err);
    }
  }, []);

  const fetchCloudConsent = useCallback(async () => {
    try {
      const status = await invoke<CloudAiConsentStatus>('get_cloud_ai_consent');
      setCloudAiConsent(status.enabled);
    } catch (err) {
      // Fail closed in the UI too: an unreadable value must not appear enabled.
      console.warn('Failed to fetch cloud AI consent:', err);
      setCloudAiConsent(false);
    }
  }, []);

  useEffect(() => {
    fetchStatus();
    fetchModel();
    fetchAutoInvestigate();
    fetchCloudConsent();
  }, [fetchStatus, fetchModel, fetchAutoInvestigate, fetchCloudConsent]);

  const handleSaveKey = async () => {
    if (!apiKey.trim()) {
      setSaveMessage({ type: 'error', text: 'Please enter an API key' });
      return;
    }

    if (!apiKey.startsWith('nvapi-')) {
      setSaveMessage({ type: 'error', text: 'Invalid NVIDIA API key format. Expected key starting with "nvapi-"' });
      return;
    }

    setIsSaving(true);
    setSaveMessage(null);

    try {
      const result = await invoke<SetApiKeyResponse>('set_nvidia_api_key', { request: { key: apiKey } });
      if (result.success) {
        setSaveMessage({ type: 'success', text: result.message });
        setApiKey('');
        fetchStatus();
      } else {
        setSaveMessage({ type: 'error', text: result.message });
      }
    } catch (err) {
      setSaveMessage({ type: 'error', text: `Failed to save: ${err}` });
    } finally {
      setIsSaving(false);
    }
  };

  const handleDeleteKey = async () => {
    setIsSaving(true);
    setSaveMessage(null);

    try {
      const result = await invoke<SetApiKeyResponse>('delete_nvidia_api_key');
      if (result.success) {
        setSaveMessage({ type: 'success', text: result.message });
        fetchStatus();
      } else {
        setSaveMessage({ type: 'error', text: result.message });
      }
    } catch (err) {
      setSaveMessage({ type: 'error', text: `Failed to delete: ${err}` });
    } finally {
      setIsSaving(false);
    }
  };

  const handleTestKey = async () => {
    setIsTesting(true);
    setTestMessage(null);

    try {
      const result = await invoke<TestApiKeyResponse>('test_nvidia_api_key');
      setTestMessage({ type: result.success ? 'success' : 'error', text: result.message });
      if (result.success) {
        fetchStatus();
      }
    } catch (err) {
      setTestMessage({ type: 'error', text: `Test failed: ${err}` });
    } finally {
      setIsTesting(false);
    }
  };

  const handleSaveAutoInvestigate = async (enabled: boolean) => {
    setIsSavingAuto(true);
    setAutoSaveMessage(null);

    try {
      const result = await invoke<SetAutoInvestigateResponse>('set_auto_investigate', { request: { enabled } });
      if (result.success) {
        setAutoSaveMessage({ type: 'success', text: result.message });
        setAutoInvestigateEnabled(enabled);
      } else {
        setAutoSaveMessage({ type: 'error', text: result.message });
        setAutoInvestigateEnabled(!enabled); // Revert on failure
      }
    } catch (err) {
      setAutoSaveMessage({ type: 'error', text: `Failed to save: ${err}` });
      setAutoInvestigateEnabled(!enabled); // Revert on failure
    } finally {
      setIsSavingAuto(false);
    }
  };

  const handleSaveConsent = async (enabled: boolean) => {
    setIsSavingConsent(true);
    setConsentSaveMessage(null);

    try {
      const result = await invoke<SetCloudAiConsentResponse>('set_cloud_ai_consent', { request: { enabled } });
      if (result.success) {
        setConsentSaveMessage({ type: 'success', text: result.message });
        setCloudAiConsent(enabled);
      } else {
        setConsentSaveMessage({ type: 'error', text: result.message });
        setCloudAiConsent(!enabled); // Revert UI on failure
      }
    } catch (err) {
      setConsentSaveMessage({ type: 'error', text: `Failed to save consent: ${err}` });
      setCloudAiConsent(!enabled); // Revert UI on failure
    } finally {
      setIsSavingConsent(false);
    }
  };

  const handleConsentSwitch = (enabled: boolean) => {
    if (isSavingConsent) return;
    handleSaveConsent(enabled);
  };

  const getStatusLabel = (source: string) => {
    switch (source) {
      case 'credential_manager':
        return 'Stored securely in Windows Credential Manager (DPAPI)';
      case 'environment':
        return 'Loaded from NVIDIA_API_KEY environment variable';
      default:
        return 'No API key configured';
    }
  };

  const getStatusColor = (hasKey: boolean) => hasKey ? 'var(--accent-green)' : 'var(--text-muted)';

  return (
    <main className="main">
      <section className="page-view" aria-labelledby="settings-title">
        <header className="page-top">
          <div>
            <div className="eyebrow">WORKSPACE / SETTINGS</div>
            <h1 id="settings-title">Settings</h1>
            <p className="page-description">
              Configure AVYX AI provider settings and manage your NVIDIA API credentials.
            </p>
          </div>
        </header>

        <div className="settings-grid">
          <section className="settings-card" aria-labelledby="ai-provider-heading">
            <div className="settings-card-header">
              <div className="card-icon" aria-hidden="true">
                <AiSparkIcon size={24} />
              </div>
              <div>
                <h2 id="ai-provider-heading">NVIDIA NIM AI Provider</h2>
                <p className="card-description">Configure the NVIDIA API key for AI-powered incident investigations.</p>
              </div>
            </div>

            <div className="settings-section">
              <div className="status-display">
                <div className="status-indicator">
                  <span
                    className="status-dot"
                    style={{ backgroundColor: getStatusColor(apiKeyStatus.has_key) }}
                    aria-hidden="true"
                  />
                  <span className="status-text">
                    {apiKeyStatus.has_key ? 'API Key Configured' : 'No API Key Configured'}
                  </span>
                </div>
                <p className="status-detail">{getStatusLabel(apiKeyStatus.source)}</p>
              </div>

              <div className="settings-divider" />

              <div className="settings-form">
                <div className="form-group">
                  <label htmlFor="nvidia-api-key" className="form-label">
                    NVIDIA API Key
                    <span className="required" aria-hidden="true">*</span>
                  </label>
                  <div className="input-wrapper">
                    <input
                      id="nvidia-api-key"
                      type={showKey ? 'text' : 'password'}
                      className="form-input"
                      placeholder="nvapi-..."
                      value={apiKey}
                      onChange={(e) => setApiKey(e.target.value)}
                      aria-label="NVIDIA API Key"
                      autoComplete="off"
                    />
                    <button
                      type="button"
                      className="icon-button"
                      onClick={() => setShowKey(!showKey)}
                      aria-label={showKey ? 'Hide API key' : 'Show API key'}
                    >
                      {showKey ? '🙈' : '👁️'}
                    </button>
                  </div>
                  <p className="form-hint">
                    Get your API key from <a href="https://build.nvidia.com/explore/discover" target="_blank" rel="noopener noreferrer">NVIDIA API Catalog</a>.
                    Keys starting with <code>nvapi-</code> are stored securely in Windows Credential Manager (DPAPI).
                    Storing a key does not grant permission to send incident evidence — see Cloud AI Consent below.
                  </p>
                </div>

                <div className="form-actions">
                  <button
                    type="button"
                    className="btn-primary"
                    onClick={handleSaveKey}
                    disabled={isSaving || !apiKey.trim()}
                  >
                    {isSaving ? 'Saving...' : 'Save API Key'}
                  </button>

                  {apiKeyStatus.has_key && apiKeyStatus.source === 'credential_manager' && (
                    <button
                      type="button"
                      className="btn-danger"
                      onClick={handleDeleteKey}
                      disabled={isSaving}
                    >
                      Remove Stored Key
                    </button>
                  )}
                </div>

                {saveMessage && (
                  <div className={`form-message ${saveMessage.type}`}>
                    {saveMessage.text}
                  </div>
                )}

                <div className="settings-divider" />

                <div className="form-group">
                  <label className="form-label">Automatic AI Investigations</label>
                  <div className="toggle-wrapper">
                    <div className="toggle-label">
                      <span className="toggle-title">Enable automatic investigations</span>
                      <span className="toggle-description">
                        When enabled, new Critical, Error and Warning incidents are automatically queued for AI analysis
                        (Critical priority 20, Error 10, Warning 5). This is a local queueing policy and is independent of
                        cloud AI consent.
                      </span>
                    </div>
                    <button
                      type="button"
                      className={`toggle-switch ${autoInvestigateEnabled ? 'on' : 'off'}`}
                      onClick={() => handleSaveAutoInvestigate(!autoInvestigateEnabled)}
                      disabled={isSavingAuto}
                      aria-label={autoInvestigateEnabled ? 'Disable automatic investigations' : 'Enable automatic investigations'}
                      aria-pressed={autoInvestigateEnabled}
                    >
                      <span className="toggle-thumb" />
                    </button>
                  </div>
                  {autoSaveMessage && (
                    <div className={`form-message ${autoSaveMessage.type}`}>
                      {autoSaveMessage.text}
                    </div>
                  )}
                </div>

                <div className="settings-divider" />

                <div className="form-group">
                  <label className="form-label">Test Connection</label>
                  <div className="form-actions">
                    <button
                      type="button"
                      className="btn-secondary"
                      onClick={handleTestKey}
                      disabled={isTesting || !apiKeyStatus.has_key}
                    >
                      {isTesting ? 'Testing...' : 'Test API Key'}
                    </button>
                  </div>
                  <p className="form-hint">
                    A separate, explicitly user-initiated authentication check. It never sends incident evidence and does
                    not require cloud AI consent.
                  </p>
                  {testMessage && (
                    <div className={`form-message ${testMessage.type}`}>
                      {testMessage.text}
                    </div>
                  )}
                </div>
              </div>
            </div>
          </section>

          <section className="settings-card" aria-labelledby="model-heading">
            <div className="settings-card-header">
              <div className="card-icon" aria-hidden="true">
                <SettingsIcon size={24} />
              </div>
              <div>
                <h2 id="model-heading">Model Configuration</h2>
                <p className="card-description">Current NVIDIA NIM model used for investigations.</p>
              </div>
            </div>

            <div className="settings-section">
              <div className="model-info">
                <div className="model-display">
                  <span className="model-label">Active Model</span>
                  <code className="model-value">{currentModel}</code>
                </div>
                <p className="model-note">
                  Model is configured via the <code>NVIDIA_MODEL</code> environment variable.
                  Default: <code>nvidia/nemotron-3.5-lightning-30b-a3b</code>
                </p>
                <p className="model-note">
                  Fallback models (in order): <code>nvidia/nemotron-3-ultra-550b-a55b</code>
                </p>
              </div>
            </div>
          </section>

          <section className="settings-card" aria-labelledby="cloud-consent-heading">
            <div className="settings-card-header">
              <div className="card-icon" aria-hidden="true">
                <ShieldCheckIcon size={24} />
              </div>
              <div>
                <h2 id="cloud-consent-heading">Cloud AI Consent</h2>
                <p className="card-description">
                  Explicit permission required before AVYX may transmit any diagnostic evidence to NVIDIA.
                </p>
              </div>
            </div>

            <div className="settings-section">
              <div className="toggle-wrapper">
                <div className="toggle-label">
                  <span className="toggle-title">Allow cloud AI investigations</span>
                  <span className="toggle-description">
                    {cloudAiConsent
                      ? 'Enabled — redacted diagnostic evidence may be sent to NVIDIA for eligible queued investigations.'
                      : 'Disabled — no incident evidence is sent to NVIDIA. Local monitoring and storage continue normally.'}
                  </span>
                </div>
                <button
                  type="button"
                  className={`toggle-switch ${cloudAiConsent ? 'on' : 'off'}`}
                  onClick={() => handleConsentSwitch(!cloudAiConsent)}
                  disabled={isSavingConsent}
                  aria-label={cloudAiConsent ? 'Disable cloud AI consent' : 'Enable cloud AI consent'}
                  aria-pressed={cloudAiConsent}
                >
                  <span className="toggle-thumb" />
                </button>
              </div>

              {consentSaveMessage && (
                <div className={`form-message ${consentSaveMessage.type}`}>
                  {consentSaveMessage.text}
                </div>
              )}

              <div className="settings-divider" />

              <h3 className="form-label">What this permission means</h3>
              <ul className="security-list">
                <li>
                  <strong>Destination:</strong> The NVIDIA NIM API (<code>integrate.api.nvidia.com</code>), used for
                  AI-powered analysis of Windows incidents.
                </li>
                <li>
                  <strong>Purpose:</strong> To generate diagnostic explanations and remediation guidance for detected incidents.
                </li>
                <li>
                  <strong>Data sent when enabled:</strong> Redacted event messages, event provider and Event ID metadata,
                  timestamps, application/module names and paths, and relevant diagnostic parameters.
                </li>
                <li>
                  <strong>Local data:</strong> Raw event records and generated investigation reports remain in your local
                  SQLite database at <code>%LOCALAPPDATA%\AVYX\data\avyx.db</code>. Only selected diagnostic evidence is
                  transmitted externally, and only while this permission is enabled.
                </li>
                <li>
                  <strong>Redaction:</strong> AVYX attempts to redact usernames and user-profile paths, local and UNC
                  filesystem paths, IPv4 and IPv6 addresses, hostnames, email addresses, Windows SIDs, and secret-like
                  values such as API keys and passwords. <strong>Automated redaction is best-effort and cannot guarantee
                  that every sensitive value is detected.</strong> Event IDs, provider names, exception codes, version
                  numbers and other technical identifiers are preserved.
                </li>
                <li>
                  <strong>Backlog:</strong> Enabling this permission can release investigations that were queued while
                  consent was disabled, so a backlog may be sent shortly after enabling.
                </li>
                <li>
                  <strong>Revocation:</strong> Disabling this permission prevents further outbound investigation requests.
                  Data already transmitted to NVIDIA cannot be recalled or deleted.
                </li>
                <li>
                  <strong>Already-queued work:</strong> A request that was dispatched before you disabled permission may
                  already have reached NVIDIA and cannot be cancelled.
                </li>
              </ul>
            </div>
          </section>

          <section className="settings-card" aria-labelledby="security-heading">
            <div className="settings-card-header">
              <div className="card-icon" aria-hidden="true">
                <ShieldCheckIcon size={24} />
              </div>
              <div>
                <h2 id="security-heading">Security & Privacy</h2>
                <p className="card-description">How AVYX protects your data and API credentials.</p>
              </div>
            </div>

            <div className="settings-section">
              <ul className="security-list">
                <li>
                  <strong>API Key Storage:</strong> Keys are stored exclusively in Windows Credential Manager using DPAPI encryption.
                  They are never written to disk, SQLite, configuration files, or logs.
                </li>
                <li>
                  <strong>Environment Fallback:</strong> The <code>NVIDIA_API_KEY</code> environment variable is supported as an
                  alternative key source for both development and release builds.
                </li>
                <li>
                  <strong>Zero Plaintext Exposure:</strong> The key is never exposed through the UI, IPC responses, or frontend state after saving.
                </li>
                <li>
                  <strong>Outbound Redaction:</strong> Event evidence is passed through a redaction layer before transmission to NVIDIA.
                  It targets usernames, user-profile and filesystem paths, IP addresses, hostnames, email addresses, Windows SIDs and
                  secret-like values. Automated redaction is best-effort and may not detect every sensitive value.
                </li>
                <li>
                  <strong>Explicit Cloud Consent:</strong> No incident evidence is transmitted to NVIDIA unless cloud AI consent is
                  explicitly enabled in the Cloud AI Consent card above. Automatic investigation and manual triggers are both blocked
                  without consent.
                </li>
                <li>
                  <strong>Prompt Injection Defense:</strong> Event data is framed as untrusted evidence. The model is instructed to
                  respond with a JSON object and malformed responses are rejected before being stored.
                </li>
                <li>
                  <strong>No Automatic Repairs:</strong> AVYX is advisory-only. It never modifies system files, registry, or executes commands.
                </li>
                <li>
                  <strong>Local-First:</strong> Raw event records, incidents, queue state and investigation reports remain in your local
                  SQLite database at <code>%LOCALAPPDATA%\AVYX\data\avyx.db</code>. Local monitoring and storage work without cloud consent.
                </li>
              </ul>
            </div>
          </section>
        </div>
      </section>
    </main>
  );
};

export default SettingsPage;