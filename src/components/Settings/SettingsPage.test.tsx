import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { SettingsPage } from "./SettingsPage";

// Mock Tauri invoke
const mockInvoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => mockInvoke(...args),
}));

const CONSENT_DISABLED_HINT =
  "Disabled — no incident evidence is sent to NVIDIA. Local monitoring and storage continue normally.";
const CONSENT_ENABLED_HINT =
  "Enabled — redacted diagnostic evidence may be sent to NVIDIA for eligible queued investigations.";

function defaultMocks(overrides: Record<string, unknown> = {}) {
  return (cmd: string) => {
    // Overrides take precedence over the hardcoded defaults so tests can force
    // a specific response for a single command.
    const override = overrides[cmd];
    if (override !== undefined) {
      return typeof override === "function"
        ? (override as () => unknown)()
        : Promise.resolve(override);
    }
    if (cmd === "get_nvidia_api_key_status") {
      return Promise.resolve({ has_key: false, source: "none" });
    }
    if (cmd === "get_nvidia_model") {
      return Promise.resolve("nvidia/nemotron-3.5-lightning-30b-a3b");
    }
    if (cmd === "get_auto_investigate") {
      return Promise.resolve({ enabled: true });
    }
    if (cmd === "get_cloud_ai_consent") {
      return Promise.resolve({ enabled: false });
    }
    if (cmd === "set_nvidia_api_key") {
      return Promise.resolve({ success: true, message: "Saved" });
    }
    if (cmd === "delete_nvidia_api_key") {
      return Promise.resolve({ success: true, message: "Deleted" });
    }
    if (cmd === "test_nvidia_api_key") {
      return Promise.resolve({ success: true, message: "Key format valid" });
    }
    if (cmd === "set_auto_investigate") {
      return Promise.resolve({ success: true, message: "Updated" });
    }
    if (cmd === "set_cloud_ai_consent") {
      return Promise.resolve({ success: true, message: "Updated" });
    }
    return Promise.reject(new Error(`Unknown command: ${cmd}`));
  };
}

describe("SettingsPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockInvoke.mockImplementation(defaultMocks());
  });

  afterEach(() => {
    vi.clearAllMocks();
  });

  it("renders the settings page header", () => {
    render(<SettingsPage />);
    expect(screen.getByRole("heading", { name: "Settings" })).toBeInTheDocument();
    expect(screen.getByText("NVIDIA NIM AI Provider")).toBeInTheDocument();
  });

  it("displays 'No API Key Configured' when no key is set", async () => {
    render(<SettingsPage />);
    expect(screen.getByText("No API Key Configured")).toBeInTheDocument();
  });

  it("displays credential manager source when key is stored", async () => {
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === "get_nvidia_api_key_status") {
        return Promise.resolve({ has_key: true, source: "credential_manager" });
      }
      if (cmd === "get_nvidia_model") {
        return Promise.resolve("nvidia/nemotron-3.5-lightning-30b-a3b");
      }
      if (cmd === "get_auto_investigate") {
        return Promise.resolve({ enabled: true });
      }
      return Promise.reject(new Error(`Unknown command: ${cmd}`));
    });
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByText("Stored securely in Windows Credential Manager (DPAPI)")).toBeInTheDocument();
    });
  });

  it("shows error when saving empty key", async () => {
    render(<SettingsPage />);
    const input = screen.getByPlaceholderText("nvapi-...");
    fireEvent.change(input, { target: { value: "" } });
    // Button should be disabled when key is empty
    expect(screen.getByText("Save API Key")).toBeDisabled();
  });

  it("shows error for invalid key format", async () => {
    render(<SettingsPage />);
    const input = screen.getByPlaceholderText("nvapi-...");
    fireEvent.change(input, { target: { value: "invalid-key" } });
    fireEvent.click(screen.getByText("Save API Key"));
    expect(screen.getByText("Invalid NVIDIA API key format. Expected key starting with \"nvapi-\"")).toBeInTheDocument();
  });

  it("displays current model from backend", async () => {
    render(<SettingsPage />);
    // The model appears in the model-value code element and the default text
    const modelElements = screen.getAllByText("nvidia/nemotron-3.5-lightning-30b-a3b");
    expect(modelElements.length).toBeGreaterThan(0);
  });

  // ---- Test API Key flow tests ----

  it("disables Test API Key button when no key configured", () => {
    render(<SettingsPage />);
    expect(screen.getByText("Test API Key")).toBeDisabled();
  });

  it("shows success message when test API key succeeds", async () => {
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === "get_nvidia_api_key_status") {
        return Promise.resolve({ has_key: true, source: "credential_manager" });
      }
      if (cmd === "get_nvidia_model") {
        return Promise.resolve("nvidia/nemotron-3.5-lightning-30b-a3b");
      }
      if (cmd === "get_auto_investigate") {
        return Promise.resolve({ enabled: true });
      }
      if (cmd === "test_nvidia_api_key") {
        return Promise.resolve({ success: true, message: "Key is valid" });
      }
      return Promise.reject(new Error(`Unknown command: ${cmd}`));
    });
    render(<SettingsPage />);
    // Wait for status to load so the Test button becomes enabled
    await waitFor(() => {
      expect(screen.getByText("Test API Key")).not.toBeDisabled();
    });
    fireEvent.click(screen.getByText("Test API Key"));
    await waitFor(() => {
      expect(screen.getByText("Key is valid")).toBeInTheDocument();
    });
  });

  it("shows error message when test API key fails", async () => {
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === "get_nvidia_api_key_status") {
        return Promise.resolve({ has_key: true, source: "credential_manager" });
      }
      if (cmd === "get_nvidia_model") {
        return Promise.resolve("nvidia/nemotron-3.5-lightning-30b-a3b");
      }
      if (cmd === "get_auto_investigate") {
        return Promise.resolve({ enabled: true });
      }
      if (cmd === "test_nvidia_api_key") {
        return Promise.resolve({ success: false, message: "Invalid API key" });
      }
      return Promise.reject(new Error(`Unknown command: ${cmd}`));
    });
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByText("Test API Key")).not.toBeDisabled();
    });
    fireEvent.click(screen.getByText("Test API Key"));
    await waitFor(() => {
      expect(screen.getByText("Invalid API key")).toBeInTheDocument();
    });
  });

  it("shows Testing... state while test is in progress", async () => {
    let resolveTest: ((value: unknown) => void) | null = null;
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === "get_nvidia_api_key_status") {
        return Promise.resolve({ has_key: true, source: "credential_manager" });
      }
      if (cmd === "get_nvidia_model") {
        return Promise.resolve("nvidia/nemotron-3.5-lightning-30b-a3b");
      }
      if (cmd === "get_auto_investigate") {
        return Promise.resolve({ enabled: true });
      }
      if (cmd === "test_nvidia_api_key") {
        return new Promise((resolve) => {
          resolveTest = resolve;
        });
      }
      return Promise.reject(new Error(`Unknown command: ${cmd}`));
    });
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByText("Test API Key")).not.toBeDisabled();
    });
    fireEvent.click(screen.getByText("Test API Key"));
    expect(screen.getByText("Testing...")).toBeInTheDocument();
    resolveTest!(undefined);
    resolveTest = null;
    await waitFor(() => {
      expect(screen.queryByText("Testing...")).not.toBeInTheDocument();
    });
  });

  // ---- Cloud AI consent tests (Wave 57) ----

  it("shows cloud AI consent visibly disabled for a fresh installation", async () => {
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByText("Cloud AI Consent")).toBeInTheDocument();
    });
    const toggle = screen.getByRole("button", { name: "Enable cloud AI consent" });
    expect(toggle).toHaveAttribute("aria-pressed", "false");
    expect(
      screen.getByText(CONSENT_DISABLED_HINT)
    ).toBeInTheDocument();
  });

  it("requests cloud consent state on mount", async () => {
    render(<SettingsPage />);
    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("get_cloud_ai_consent");
    });
  });

  it("enabling consent persists it and shows the enabled disclosure", async () => {
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Enable cloud AI consent" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Enable cloud AI consent" }));

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("set_cloud_ai_consent", {
        request: { enabled: true },
      });
    });
    // The toggle now reflects the enabled state (revocation path uses this too).
    await waitFor(() => {
      expect(
        screen.getByRole("button", { name: "Disable cloud AI consent" })
      ).toHaveAttribute("aria-pressed", "true");
    });
    expect(screen.getByText(CONSENT_ENABLED_HINT)).toBeInTheDocument();
  });

  it("failed consent write reverts the UI to the previous state", async () => {
    mockInvoke.mockImplementation(defaultMocks({ set_cloud_ai_consent: { success: false, message: "write failed" } }));
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Enable cloud AI consent" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Enable cloud AI consent" }));

    await waitFor(() => {
      expect(screen.getByText("write failed")).toBeInTheDocument();
    });
    // UI must revert to disabled after a failed write.
    expect(
      screen.getByRole("button", { name: "Enable cloud AI consent" })
    ).toHaveAttribute("aria-pressed", "false");
  });

  it("failed consent invoke reverts the UI to the previous state", async () => {
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === "set_cloud_ai_consent") {
        return Promise.reject(new Error("backend unavailable"));
      }
      return (defaultMocks() as (c: string) => unknown)(cmd);
    });
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Enable cloud AI consent" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Enable cloud AI consent" }));

    await waitFor(() => {
      expect(screen.getByText(/Failed to save consent/)).toBeInTheDocument();
    });
    expect(
      screen.getByRole("button", { name: "Enable cloud AI consent" })
    ).toHaveAttribute("aria-pressed", "false");
  });

  it("shows an enabled consent state when the backend reports enabled", async () => {
    mockInvoke.mockImplementation(defaultMocks({ get_cloud_ai_consent: { enabled: true } }));
    render(<SettingsPage />);
    await waitFor(() => {
      expect(
        screen.getByRole("button", { name: "Disable cloud AI consent" })
      ).toHaveAttribute("aria-pressed", "true");
    });
  });

  it("does not fetch consent as enabled when the read fails", async () => {
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === "get_cloud_ai_consent") {
        return Promise.reject(new Error("db unavailable"));
      }
      return (defaultMocks() as (c: string) => unknown)(cmd);
    });
    render(<SettingsPage />);
    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("get_cloud_ai_consent");
    });
    // Fail closed: the UI must show disabled.
    expect(
      screen.getByRole("button", { name: "Enable cloud AI consent" })
    ).toHaveAttribute("aria-pressed", "false");
  });

  it("cloud consent operates independently from automatic investigations", async () => {
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Enable cloud AI consent" })).toBeInTheDocument();
    });

    // Turning off automatic investigations must not change consent.
    fireEvent.click(screen.getByRole("button", { name: "Disable automatic investigations" }));
    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("set_auto_investigate", {
        request: { enabled: false },
      });
    });
    expect(
      screen.getByRole("button", { name: "Enable cloud AI consent" })
    ).toHaveAttribute("aria-pressed", "false");

    // Turning on consent must not change automatic investigations, which were
    // disabled a moment ago.
    fireEvent.click(screen.getByRole("button", { name: "Enable cloud AI consent" }));
    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("set_cloud_ai_consent", {
        request: { enabled: true },
      });
    });
    expect(
      screen.getByRole("button", { name: "Enable automatic investigations" })
    ).toHaveAttribute("aria-pressed", "false");
  });

  it("discloses the destination, purpose, redaction limits and revocation", async () => {
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByText("What this permission means")).toBeInTheDocument();
    });
    expect(screen.getByText(/integrate\.api\.nvidia\.com/)).toBeInTheDocument();
    expect(
      screen.getByText(/AI-powered analysis of Windows incidents/)
    ).toBeInTheDocument();
    expect(
      screen.getByText(/Redacted event messages, event provider and Event ID metadata/)
    ).toBeInTheDocument();
    expect(
      screen.getAllByText(/Automated redaction is best-effort/).length
    ).toBeGreaterThan(0);
    expect(
      screen.getByText(/Enabling this permission can release investigations/)
    ).toBeInTheDocument();
    expect(
      screen.getByText(/Data already transmitted to NVIDIA cannot be recalled/)
    ).toBeInTheDocument();
  });

  it("explains that saving an API key does not grant consent", async () => {
    render(<SettingsPage />);
    await waitFor(() => {
      expect(
        screen.getByText(/Storing a key does not grant permission to send incident evidence/)
      ).toBeInTheDocument();
    });
  });

  it("keeps the API key test separate from incident evidence", async () => {
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByText("Test Connection")).toBeInTheDocument();
    });
    expect(
      screen.getByText(/It never sends incident evidence and does not require cloud AI consent/)
    ).toBeInTheDocument();
  });

  it("corrects the Security & Privacy claims", async () => {
    render(<SettingsPage />);
    await waitFor(() => {
      expect(screen.getByText("Security & Privacy")).toBeInTheDocument();
    });
    // Must not claim usernames/paths/IPs are redacted as an unconditional fact.
    expect(
      screen.queryByText(/Event evidence is sanitized \(usernames, paths, IPs redacted\)/)
    ).not.toBeInTheDocument();
    // Must not claim NVIDIA_API_KEY is development-only.
    expect(
      screen.queryByText(/The NVIDIA_API_KEY environment variable is supported as a development fallback only/)
    ).not.toBeInTheDocument();
    expect(
      screen.getByText(/alternative key source for both development and release builds/)
    ).toBeInTheDocument();
  });

  it("describes automatic investigations as covering Warning events too", async () => {
    render(<SettingsPage />);
    await waitFor(() => {
      expect(
        screen.getByText(/new Critical, Error and Warning incidents are automatically queued/)
      ).toBeInTheDocument();
    });
  });
});
