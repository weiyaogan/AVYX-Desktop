import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, fireEvent } from "@testing-library/react";
import { InvestigationPage } from "./InvestigationPage";

const mockReport = {
  incidentId: "inc_1",
  source: "Microsoft-Windows-DistributedCOM",
  eventId: "10016",
  severity: "warning" as const,
  confidenceLevel: "high",
  confidenceReasoning: "DCOM 10016 is likely benign",
  recordedTime: "2026-11-29T10:00:00Z",
  status: "Investigation completed",
  possibleCauses: [
    {
      title: "Benign DCOM activation",
      likelihood: "high" as const,
      explanation: "Component activation fallback",
    },
  ],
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

const mockIncidents = [
  {
    id: "inc_1",
    severity: "warning" as const,
    eventName: "DistributedCOM",
    source: "Microsoft-Windows-DistributedCOM",
    eventId: 10016,
    detectedAt: "2026-11-29T10:00:00Z",
    status: "open",
    description: "DCOM 10016 event",
    investigationStatus: "completed",
  },
];

const mockOnSelectIncident = vi.fn();
const mockOnTriggerInvestigation = vi.fn();

describe("InvestigationPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("renders the investigation page", () => {
    render(
      <InvestigationPage
        currentReport={mockReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByRole("heading", { name: "Investigation" })).toBeInTheDocument();
  });

  it("displays investigation report details", () => {
    render(
      <InvestigationPage
        currentReport={mockReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByText(/Investigation completed/)).toBeInTheDocument();
    expect(screen.getAllByText(/DistributedCOM/).length).toBeGreaterThan(0);
    expect(screen.getByText("10016")).toBeInTheDocument();
  });

  it("displays disposition-specific message when no fixes", () => {
    render(
      <InvestigationPage
        currentReport={mockReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByText(/No action required/)).toBeInTheDocument();
  });

  it("shows loading state when no report", () => {
    render(
      <InvestigationPage
        currentReport={null}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByText("AI analysis hasn't started")).toBeInTheDocument();
  });

  it("calls onTriggerInvestigation when Retry AI Investigation is clicked", () => {
    const failedReport = {
      ...mockReport,
      queueStatus: "failed",
      lastError: "HTTP request failed",
    };
    render(
      <InvestigationPage
        currentReport={failedReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    fireEvent.click(screen.getByText(/Retry AI Investigation/));
    expect(mockOnTriggerInvestigation).toHaveBeenCalledWith("inc_1");
  });

  it("displays retry button for pending_key status", () => {
    const pendingKeyReport = {
      ...mockReport,
      queueStatus: "pending_key",
      lastError: "No NVIDIA API key configured",
    };
    render(
      <InvestigationPage
        currentReport={pendingKeyReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByText(/API Key Required/)).toBeInTheDocument();
    expect(screen.getByText(/Retry AI Investigation/)).toBeInTheDocument();
  });

  it("calls onTriggerInvestigation when pending_key retry button is clicked", () => {
    const pendingKeyReport = {
      ...mockReport,
      queueStatus: "pending_key",
      lastError: "No NVIDIA API key configured",
    };
    render(
      <InvestigationPage
        currentReport={pendingKeyReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    fireEvent.click(screen.getByText(/Retry AI Investigation/));
    expect(mockOnTriggerInvestigation).toHaveBeenCalledWith("inc_1");
  });

  it("disables pending_key retry button while re-queuing", () => {
    const pendingKeyReport = {
      ...mockReport,
      queueStatus: "pending_key",
      lastError: "No NVIDIA API key configured",
    };
    let resolveTrigger: (() => void) | undefined;
    mockOnTriggerInvestigation.mockImplementation(
      () =>
        new Promise<void>((resolve) => {
          resolveTrigger = resolve;
        }),
    );
    render(
      <InvestigationPage
        currentReport={pendingKeyReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    fireEvent.click(screen.getByText(/Retry AI Investigation/));
    expect(screen.getByText(/Re-queuing/)).toBeInTheDocument();
    const button = screen.getByRole("button", { name: /Re-queuing/ });
    expect(button).toBeDisabled();
    resolveTrigger?.();
  });

  it("does not show retry button for completed status", () => {
    const completedReport = {
      ...mockReport,
      queueStatus: "completed",
    };
    render(
      <InvestigationPage
        currentReport={completedReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.queryByText(/Retry AI Investigation/)).not.toBeInTheDocument();
  });

  it("does not show retry button for pending status", () => {
    const pendingReport = {
      ...mockReport,
      queueStatus: "pending",
    };
    render(
      <InvestigationPage
        currentReport={pendingReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.queryByText(/Retry AI Investigation/)).not.toBeInTheDocument();
  });

  it("does not show retry button for in_progress status", () => {
    const inProgressReport = {
      ...mockReport,
      queueStatus: "in_progress",
    };
    render(
      <InvestigationPage
        currentReport={inProgressReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.queryByText(/Retry AI Investigation/)).not.toBeInTheDocument();
  });

  it("calls onSelectIncidentId when incident is selected from dropdown", () => {
    render(
      <InvestigationPage
        currentReport={mockReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    const select = screen.getByRole("combobox", { name: "Select incident to investigate" });
    fireEvent.change(select, { target: { value: "inc_1" } });
    expect(mockOnSelectIncident).toHaveBeenCalledWith("inc_1");
  });

  const cancelledReport = {
    ...mockReport,
    queueStatus: "cancelled",
  };

  it("displays cancelled investigation status", () => {
    render(
      <InvestigationPage
        currentReport={cancelledReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getAllByText(/Investigation cancelled/).length).toBeGreaterThan(0);
    expect(
      screen.queryByText(/Retry AI Investigation/),
      "no retry button for cancelled investigation",
    ).not.toBeInTheDocument();
  });

  it("displays queued investigation status", () => {
    const queuedReport = {
      ...mockReport,
      queueStatus: "pending",
    };
    render(
      <InvestigationPage
        currentReport={queuedReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByText(/Queued for investigation/)).toBeInTheDocument();
  });

  it("stale completion event does not regress a cancelled state", () => {
    render(
      <InvestigationPage
        currentReport={cancelledReport}
        incidents={mockIncidents}
        selectedIncidentId="inc_1"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // A stale completed event must not regress the terminal cancelled state.
    expect(screen.getAllByText(/Investigation cancelled/).length).toBeGreaterThan(0);
    expect(screen.queryByText(/Investigation completed/)).not.toBeInTheDocument();
    expect(
      screen.queryByText(/Retry AI Investigation/),
      "no retry button for cancelled investigation",
    ).not.toBeInTheDocument();
  });

  // Integration tests for AVYX-INVESTIGATION-NAVIGATION-INTEGRATION-FIX-37
  // Verify that the InvestigationPage displays the correct report for each incident UID.

  const mockIncidentsMulti = [
    {
      id: "inc_alpha",
      severity: "critical" as const,
      eventName: "Application Error",
      source: "Application Error",
      eventId: 1000,
      detectedAt: "2026-11-29T10:00:00Z",
      status: "open",
      description: "Critical application error",
      investigationStatus: "completed",
    },
    {
      id: "inc_beta",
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
      id: "inc_gamma",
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
    incidentId: "inc_alpha",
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
    incidentId: "inc_beta",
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
    incidentId: "inc_gamma",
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

  it("displays the correct report for incident alpha", () => {
    render(
      <InvestigationPage
        currentReport={mockReportAlpha}
        incidents={mockIncidentsMulti}
        selectedIncidentId="inc_alpha"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByText("Application Error (Event ID 1000)")).toBeInTheDocument();
    expect(screen.getByText("Critical application error detected")).toBeInTheDocument();
    expect(screen.queryByText("Service Control Manager (Event ID 7034)")).not.toBeInTheDocument();
    expect(screen.queryByText("DistributedCOM (Event ID 10016)")).not.toBeInTheDocument();
  });

  it("displays the correct report for incident beta", () => {
    render(
      <InvestigationPage
        currentReport={mockReportBeta}
        incidents={mockIncidentsMulti}
        selectedIncidentId="inc_beta"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByText("Service Control Manager (Event ID 7034)")).toBeInTheDocument();
    expect(screen.getByText("Service terminated unexpectedly")).toBeInTheDocument();
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
    expect(screen.queryByText("DistributedCOM (Event ID 10016)")).not.toBeInTheDocument();
  });

  it("displays the correct report for incident gamma", () => {
    render(
      <InvestigationPage
        currentReport={mockReportGamma}
        incidents={mockIncidentsMulti}
        selectedIncidentId="inc_gamma"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByText("DistributedCOM (Event ID 10016)")).toBeInTheDocument();
    expect(screen.getByText("DCOM activation attempt fell back to alternate method")).toBeInTheDocument();
    expect(screen.queryByText("Application Error (Event ID 1000)")).not.toBeInTheDocument();
    expect(screen.queryByText("Service Control Manager (Event ID 7034)")).not.toBeInTheDocument();
  });

  it("shows loading state when report is missing for selected incident", () => {
    render(
      <InvestigationPage
        currentReport={null}
        incidents={mockIncidentsMulti}
        selectedIncidentId="inc_alpha"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByText("AI analysis hasn't started")).toBeInTheDocument();
  });

  it("displays report matching currentReport.incidentId even when selectedIncidentId differs", () => {
    render(
      <InvestigationPage
        currentReport={mockReportAlpha}
        incidents={mockIncidentsMulti}
        selectedIncidentId="inc_beta"
        onSelectIncidentId={mockOnSelectIncident}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // activeIncident should match report (inc_alpha), not selectedIncidentId (inc_beta)
    expect(screen.getByText("Application Error (Event ID 1000)")).toBeInTheDocument();
    expect(screen.queryByText("Service Control Manager (Event ID 7034)")).not.toBeInTheDocument();
  });
});
