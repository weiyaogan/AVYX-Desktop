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

  useEffect(() => {
    fetchStatus();
    fetchModel();
    fetchAutoInvestigate();
  }, [fetchStatus, fetchModel, fetchAutoInvestigate]);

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
                        When enabled, new Critical and Error incidents are automatically queued for AI analysis.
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
                  Fallback models (in order): <code>nvidia/nemotron-3-ultra-550b-a55b</code>,
                  <code>meta/llama-3.1-70b-instruct</code>
                </p>
              </div>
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
                  <strong>Environment Fallback:</strong> The <code>NVIDIA_API_KEY</code> environment variable is supported as a development fallback only.
                </li>
                <li>
                  <strong>Zero Plaintext Exposure:</strong> The key is never exposed through the UI, IPC responses, or frontend state after saving.
                </li>
                <li>
                  <strong>Data Minimization:</strong> Event evidence is sanitized (usernames, paths, IPs redacted) before transmission to NVIDIA.
                </li>
                <li>
                  <strong>Prompt Injection Defense:</strong> All event data is framed as untrusted evidence with strict JSON schema validation.
                </li>
                <li>
                  <strong>No Automatic Repairs:</strong> AVYX is advisory-only. It never modifies system files, registry, or executes commands.
                </li>
                <li>
                  <strong>Local-First:</strong> All incident data and investigation reports remain in your local SQLite database at <code>%LOCALAPPDATA%\AVYX\data\avyx.db</code>.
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