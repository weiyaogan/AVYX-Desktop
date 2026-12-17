import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { SettingsPage } from "./SettingsPage";

// Mock Tauri invoke
const mockInvoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => mockInvoke(...args),
}));

describe("SettingsPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    // Default mock: no key configured
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === "get_nvidia_api_key_status") {
        return Promise.resolve({ has_key: false, source: "none" });
      }
      if (cmd === "get_nvidia_model") {
        return Promise.resolve("nvidia/nemotron-3.5-lightning-30b-a3b");
      }
      if (cmd === "get_auto_investigate") {
        return Promise.resolve({ enabled: true });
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
      return Promise.reject(new Error(`Unknown command: ${cmd}`));
    });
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
});
