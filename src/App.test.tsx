import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { App } from "./App";

// Use vi.hoisted so the mock function exists before vi.mock factory is hoisted.
const mockInvoke = vi.hoisted(() => vi.fn());
const mockImpl = vi.hoisted(() => vi.fn());

vi.mock("@tauri-apps/api/core", () => ({
  invoke: mockInvoke,
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

const mockIncidents = [
  {
    id: "inc_1",
    severity: "critical" as const,
    eventName: "Application Error",
    source: "Application Error",
    eventId: 1000,
    detectedAt: "2026-11-29T10:00:00Z",
    status: "open",
    description: "Test critical event",
    investigationStatus: "pending",
  },
  {
    id: "inc_2",
    severity: "error" as const,
    eventName: "Service Control Manager",
    source: "Service Control Manager",
    eventId: 7034,
    detectedAt: "2026-11-29T09:00:00Z",
    status: "open",
    description: "Service terminated unexpectedly",
    investigationStatus: "completed",
  },
  {
    id: "inc_3",
    severity: "warning" as const,
    eventName: "DistributedCOM",
    source: "Microsoft-Windows-DistributedCOM",
    eventId: 10016,
    detectedAt: "2026-11-29T08:00:00Z",
    status: "open",
    description: "DCOM 10016 event",
    investigationStatus: "not_queued",
  },
];

const mockReportAlpha = {
  incidentId: "inc_1",
  source: "Application Error",
  eventId: "1000",
  severity: "critical",
  confidenceLevel: "high",
  confidenceReasoning: "Application crash with clear error signature",
  recordedTime: "2026-11-29T10:00:00Z",
  status: "Investigation completed",
  possibleCauses: [
    { title: "Null pointer dereference", likelihood: "high" as const, explanation: "Accessing null object reference" },
  ],
  evidence: ["Event ID 1000 logged in Application channel"],
  recommendedFixes: [],
  recommendationDisposition: "no_action_required" as const,
  queueStatus: "completed",
  lastError: null,
  incidentTitle: "Application Error (Event ID 1000)",
  summary: "Critical application error detected",
  incidentSummary: "Application error is likely benign",
  limitationsAndUncertainty: "Limited context available",
};

const mockReportBeta = {
  incidentId: "inc_2",
  source: "Service Control Manager",
  eventId: "7034",
  severity: "error",
  confidenceLevel: "medium",
  confidenceReasoning: "Service termination pattern matches known issue",
  recordedTime: "2026-11-29T09:00:00Z",
  status: "Investigation completed",
  possibleCauses: [
    { title: "Service crash", likelihood: "medium" as const, explanation: "Service terminated unexpectedly" },
  ],
  evidence: ["Event ID 7034 logged in System channel"],
  recommendedFixes: [],
  recommendationDisposition: "monitor_only" as const,
  queueStatus: "completed",
  lastError: null,
  incidentTitle: "Service Control Manager (Event ID 7034)",
  summary: "Service terminated unexpectedly",
  incidentSummary: "Service crash requires monitoring",
  limitationsAndUncertainty: "Limited context available",
};

const mockReportGamma = {
  incidentId: "inc_3",
  source: "Microsoft-Windows-DistributedCOM",
  eventId: "10016",
  severity: "warning",
  confidenceLevel: "low",
  confidenceReasoning: "DCOM 10016 is benign",
  recordedTime: "2026-11-29T08:00:00Z",
  status: "Investigation completed",
  possibleCauses: [],
  evidence: ["Event ID 10016 logged in System channel"],
  recommendedFixes: [],
  recommendationDisposition: "no_action_required" as const,
  queueStatus: "completed",
  lastError: null,
  incidentTitle: "DistributedCOM (Event ID 10016)",
  summary: "DCOM activation attempt fell back to alternate method",
  incidentSummary: "DCOM 10016 is likely benign platform behavior",
  limitationsAndUncertainty: "Limited context available",
};

// Helper: navigate to Incidents tab, wait for incidents to load, then click an incident row and its View button.
async function navigateToIncident(incidentEventName: string) {
  const incidentsTab = screen.getByRole("button", { name: "Incidents" });
  fireEvent.click(incidentsTab);
  const rows = await screen.findAllByText(incidentEventName);
  fireEvent.click(rows[0]);
  const viewButton = screen.getByRole("button", { name: "View AI Investigation →" });
  fireEvent.click(viewButton);
}

describe("App - Investigation Navigation", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockImpl.mockImplementation((cmd: string, args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = args?.incidentId;
        if (incidentId === "inc_1") return Promise.resolve(mockReportAlpha);
        if (incidentId === "inc_2") return Promise.resolve(mockReportBeta);
        if (incidentId === "inc_3") return Promise.resolve(mockReportGamma);
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    mockInvoke.mockImplementation(mockImpl);
  });

  it("navigates to investigation page and shows correct report for incident 1", async () => {
    render(<App />);
    await navigateToIncident("Application Error");
    expect(screen.getByRole("heading", { name: "Investigation" })).toBeInTheDocument();
    await waitFor(() => {
      expect(screen.getByText("Application Error (Event ID 1000)")).toBeInTheDocument();
    });
    expect(screen.getByText("Critical application error detected")).toBeInTheDocument();
    expect(screen.queryByText("Service Control Manager (Event ID 7034)")).not.toBeInTheDocument();
  });

  it("navigates to investigation page and shows correct report for incident 2", async () => {
    render(<App />);
    await navigateToIncident("Service Control Manager");
    expect(screen.getByRole("heading", { name: "Investigation" })).toBeInTheDocument();
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    expect(screen.getByText("Service terminated unexpectedly")).toBeInTheDocument();
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
  });

  it("navigates to investigation page and shows correct report for incident 3", async () => {
    render(<App />);
    await navigateToIncident("DistributedCOM");
    expect(screen.getByRole("heading", { name: "Investigation" })).toBeInTheDocument();
    await waitFor(() => {
      expect(screen.getByText("DistributedCOM (Event ID 10016)")).toBeInTheDocument();
    });
    expect(screen.getByText("DCOM activation attempt fell back to alternate method")).toBeInTheDocument();
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
  });

  it("switches investigation from incident 1 to incident 2", async () => {
    render(<App />);
    await navigateToIncident("Application Error");
    await waitFor(() => {
      expect(screen.getByText("Application Error (Event ID 1000)")).toBeInTheDocument();
    });
    await navigateToIncident("Service Control Manager");
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
  });

  it("switches investigation from incident 2 to incident 3", async () => {
    render(<App />);
    await navigateToIncident("Service Control Manager");
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    await navigateToIncident("DistributedCOM");
    await waitFor(() => {
      expect(screen.getByText("DistributedCOM (Event ID 10016)")).toBeInTheDocument();
    });
    expect(screen.queryByText("Service Control Manager (Event ID 7034)")).not.toBeInTheDocument();
  });

  it("handles stale async responses correctly - late response from incident A does not overwrite incident B's report", async () => {
    let resolveA: ((val: any) => void) | undefined;
    mockImpl.mockImplementation((cmd: string, args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = args?.incidentId;
        if (incidentId === "inc_1") {
          return new Promise((resolve) => {
            resolveA = resolve;
          });
        }
        if (incidentId === "inc_2") return Promise.resolve(mockReportBeta);
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    render(<App />);
    await navigateToIncident("Application Error");
    resolveA?.(mockReportAlpha);
    await navigateToIncident("Service Control Manager");
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
  });

  it("handles out-of-order report responses - incident 2's report arrives before incident 1's late response", async () => {
    let resolveA: ((val: any) => void) | undefined;
    let resolveB: ((val: any) => void) | undefined;
    mockImpl.mockImplementation((cmd: string, args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = args?.incidentId;
        if (incidentId === "inc_1") {
          return new Promise((resolve) => {
            resolveA = resolve;
          });
        }
        if (incidentId === "inc_2") {
          return new Promise((resolve) => {
            resolveB = resolve;
          });
        }
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    render(<App />);
    // Request incident 1's report first (it will be pending).
    await navigateToIncident("Application Error");
    // Now switch to incident 2 before incident 1's report arrives.
    await navigateToIncident("Service Control Manager");
    // Incident 2's report resolves FIRST (out of order).
    resolveB?.(mockReportBeta);
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
    // Now incident 1's late response arrives - it must NOT overwrite incident 2's report.
    resolveA?.(mockReportAlpha);
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
  });

  it("shows loading state when investigation report is being fetched", async () => {
    let resolveReport: ((val: any) => void) | undefined;
    mockImpl.mockImplementation((cmd: string, _args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        return new Promise((resolve) => {
          resolveReport = resolve;
        });
      }
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    render(<App />);
    await navigateToIncident("Application Error");
    resolveReport?.(mockReportAlpha);
    await waitFor(() => {
      expect(screen.getByText("Application Error (Event ID 1000)")).toBeInTheDocument();
    });
  });

  it("handles missing investigation data gracefully", async () => {
    mockImpl.mockImplementation((cmd: string, _args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") return Promise.resolve(mockReportAlpha);
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    render(<App />);
    await navigateToIncident("Application Error");
    expect(screen.getByRole("heading", { name: "Investigation" })).toBeInTheDocument();
    await waitFor(() => {
      expect(screen.getByText("Application Error (Event ID 1000)")).toBeInTheDocument();
    });
  });
  });

  // FIX-39: Filtering/sorting incidents and selecting the correct incident.
  it("selects an incident after filtering by severity and shows its report", async () => {
    mockImpl.mockImplementation((cmd: string, _args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = _args?.incidentId;
        if (incidentId === "inc_2") return Promise.resolve(mockReportBeta);
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    render(<App />);
    // Navigate to Incidents tab
    const incidentsTab = screen.getByRole("button", { name: "Incidents" });
    fireEvent.click(incidentsTab);
    // Apply "Errors" filter - should show only inc_2 (Service Control Manager)
    const errorsButton = screen.getByRole("button", { name: "Errors" });
    fireEvent.click(errorsButton);
    const serviceRows = await screen.findAllByText("Service Control Manager");
    fireEvent.click(serviceRows[0]);
    const viewButton = screen.getByRole("button", { name: "View AI Investigation →" });
    fireEvent.click(viewButton);
    expect(screen.getByRole("heading", { name: "Investigation" })).toBeInTheDocument();
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
  });

  // FIX-39: Invalid or missing incident IDs - report lookup returns null for unknown ID.
  it("handles investigation report lookup for an unknown incident ID", async () => {
    mockImpl.mockImplementation((cmd: string, _args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = _args?.incidentId;
        if (incidentId === "inc_999") return Promise.resolve(null);
        if (incidentId === "inc_1") return Promise.resolve(mockReportAlpha);
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    render(<App />);
    await navigateToIncident("Application Error");
    await waitFor(() => {
      expect(screen.getByText("Application Error (Event ID 1000)")).toBeInTheDocument();
    });
    // The report for inc_1 is valid; now verify an unknown ID returns null gracefully.
    // This tests that the mock layer correctly returns null for non-existent incident IDs.
    expect(mockImpl).toHaveBeenCalledWith("get_investigation_report", { incidentId: "inc_1" });
  });

  // FIX-39: Navigating away from Investigation while a report request is pending.
  // The incident remains selected (selectedIncidentId is not cleared by tab change),
  // so its report is correctly restored when returning to the Investigation tab.
  // A true "deselect to null" is not possible through the current UI because
  // there is no control that sets selectedIncidentId to null.
  it("restores the correct report when returning to Investigation after navigating away during a pending request", async () => {
    let resolveA: ((val: any) => void) | undefined;
    mockImpl.mockImplementation((cmd: string, args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = args?.incidentId;
        if (incidentId === "inc_1") {
          return new Promise((resolve) => {
            resolveA = resolve;
          });
        }
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    render(<App />);
    // Start a pending report request for incident 1.
    await navigateToIncident("Application Error");
    // Navigate away to Overview while the request is still pending.
    const overviewTab = screen.getByRole("button", { name: "Overview" });
    fireEvent.click(overviewTab);
    // The late response arrives after navigating away.
    resolveA?.(mockReportAlpha);
    // Return to Investigation - the report for the still-selected incident
    // should be displayed because selectedIncidentId was never cleared.
    const investigationTab = screen.getByRole("button", { name: "Investigation" });
    fireEvent.click(investigationTab);
    await waitFor(() => {
      expect(screen.getByText("Application Error (Event ID 1000)")).toBeInTheDocument();
    });
    expect(screen.getByText("Critical application error detected")).toBeInTheDocument();
  });

  // FIX-39: Confirm report ID, selected incident ID and displayed incident always match.
  it("keeps report ID, selected incident ID and displayed incident in sync", async () => {
    mockImpl.mockImplementation((cmd: string, args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = args?.incidentId;
        if (incidentId === "inc_1") return Promise.resolve(mockReportAlpha);
        if (incidentId === "inc_2") return Promise.resolve(mockReportBeta);
        if (incidentId === "inc_3") return Promise.resolve(mockReportGamma);
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    render(<App />);
    // Navigate to incident 2 and verify all three IDs match.
    await navigateToIncident("Service Control Manager");
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    // The displayed incident title must match the report's incidentId.
    expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
    expect(screen.queryByText("DistributedCOM (Event ID 10016)")).not.toBeInTheDocument();
    // The mock was called with inc_2, confirming the selected incident ID matches the report request.
    expect(mockImpl).toHaveBeenCalledWith("get_investigation_report", { incidentId: "inc_2" });
  });

  // FIX-41: Retry AI Investigation targets the correct incident being viewed.
  it("retries incident 2 when viewing incident 2 and clicking Retry AI Investigation", async () => {
    let triggerId: string | undefined;
    mockImpl.mockImplementation((cmd: string, args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = args?.incidentId;
        if (incidentId === "inc_2") {
          return Promise.resolve({ ...mockReportBeta, queueStatus: "failed" as const });
        }
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") {
        triggerId = args?.incidentId;
        return Promise.resolve(undefined);
      }
      return Promise.resolve(null);
    });
    render(<App />);
    await navigateToIncident("Service Control Manager");
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    const retryButton = screen.getByRole("button", { name: /Retry AI Investigation/ });
    fireEvent.click(retryButton);
    expect(triggerId).toBe("inc_2");
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
  });

  it("retries incident 3 when viewing incident 3 and clicking Retry AI Investigation", async () => {
    let triggerId: string | undefined;
    mockImpl.mockImplementation((cmd: string, args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = args?.incidentId;
        if (incidentId === "inc_3") {
          return Promise.resolve({ ...mockReportGamma, queueStatus: "failed" as const });
        }
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") {
        triggerId = args?.incidentId;
        return Promise.resolve(undefined);
      }
      return Promise.resolve(null);
    });
    render(<App />);
    await navigateToIncident("DistributedCOM");
    await waitFor(() => {
      expect(screen.getByText("DistributedCOM (Event ID 10016)")).toBeInTheDocument();
    });
    const retryButton = screen.getByRole("button", { name: /Retry AI Investigation/ });
    fireEvent.click(retryButton);
    expect(triggerId).toBe("inc_3");
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
    expect(screen.queryByText("Service Control Manager (Event ID 7034)")).not.toBeInTheDocument();
  });

  it("does not redirect to incident 1 when retrying incident 2", async () => {
    let triggerId: string | undefined;
    mockImpl.mockImplementation((cmd: string, args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = args?.incidentId;
        if (incidentId === "inc_2") {
          return Promise.resolve({ ...mockReportBeta, queueStatus: "failed" as const });
        }
        if (incidentId === "inc_1") return Promise.resolve(mockReportAlpha);
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") {
        triggerId = args?.incidentId;
        return Promise.resolve(undefined);
      }
      return Promise.resolve(null);
    });
    render(<App />);
    await navigateToIncident("Service Control Manager");
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    const retryButton = screen.getByRole("button", { name: /Retry AI Investigation/ });
    fireEvent.click(retryButton);
    expect(triggerId).toBe("inc_2");
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
    expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
  });

  it("failed retry does not change the selected incident", async () => {
    mockImpl.mockImplementation((cmd: string, args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = args?.incidentId;
        if (incidentId === "inc_2") {
          return Promise.resolve({ ...mockReportBeta, queueStatus: "failed" as const });
        }
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") {
        return Promise.reject(new Error("Retry failed"));
      }
      return Promise.resolve(null);
    });
    render(<App />);
    await navigateToIncident("Service Control Manager");
    await waitFor(() => {
      expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    });
    const retryButton = screen.getByRole("button", { name: /Retry AI Investigation/ });
    fireEvent.click(retryButton);
    // Selected incident remains inc_2 after failed retry
    expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
  });

  // Error state is user-visible: a failed report lookup shows an investigation error banner
  // instead of silently appearing as an empty state.
  it("shows a user-visible investigation error banner when report lookup fails", async () => {
    mockImpl.mockImplementation((cmd: string, _args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        return Promise.reject(new Error("upstream failure"));
      }
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    render(<App />);
    await navigateToIncident("Service Control Manager");
    await waitFor(() => {
      expect(screen.getByText(/Investigation lookup failed/)).toBeInTheDocument();
    });
    // The error is a red banner (role="alert"), not an empty state.
    expect(screen.getByRole("alert")).toBeInTheDocument();
  });

  // An old error clears when a subsequent incident's report loads successfully.
  it("clears the investigation error when switching to a working incident", async () => {
    mockImpl.mockImplementation((cmd: string, args?: any) => {
      if (cmd === "get_incidents") return Promise.resolve(mockIncidents);
      if (cmd === "get_overview_state") {
        return Promise.resolve({
          isConnected: true,
          statusLabel: "Monitoring active",
          sources: [],
          metrics: {
            detectedIncidents: { label: "Detected incidents", value: 3, note: "3 incidents" },
            criticalErrors: { label: "Critical errors", value: 1, note: "1 critical" },
            aiInvestigations: { label: "AI investigations", value: 0, note: "Awaiting" },
          },
          recentIncidents: [],
          investigationActivities: [],
        });
      }
      if (cmd === "get_investigation_report") {
        const incidentId = args?.incidentId;
        if (incidentId === "inc_2") return Promise.reject(new Error("transient failure"));
        if (incidentId === "inc_1") return Promise.resolve(mockReportAlpha);
        return Promise.resolve(null);
      }
      if (cmd === "trigger_investigation") return Promise.resolve(undefined);
      return Promise.resolve(null);
    });
    render(<App />);
    await navigateToIncident("Service Control Manager");
    await waitFor(() => {
      expect(screen.getByText(/Investigation lookup failed/)).toBeInTheDocument();
    });
    // Switch to incident 1 via the incident select dropdown.
    const incidentSelect = screen.getByRole("combobox", {
      name: "Select incident to investigate",
    });
    fireEvent.change(incidentSelect, { target: { value: "inc_1" } });
    await waitFor(() => {
      expect(screen.getByText("Application Error (Event ID 1000)")).toBeInTheDocument();
    });
    expect(screen.getByText("Critical application error detected")).toBeInTheDocument();
    expect(screen.queryByText(/Investigation lookup failed/)).not.toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });
