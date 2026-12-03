import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, fireEvent } from "@testing-library/react";
import React from "react";
import { InvestigationPage } from "./InvestigationPage";

const mockReport = {
  incidentId: "inc_1",
  source: "Microsoft-Windows-DistributedCOM",
  eventId: "10016",
  severity: "warning",
  confidenceLevel: "high",
  confidenceReasoning: "DCOM 10016 is likely benign",
  recordedTime: "2026-11-29T10:00:00Z",
  status: "Investigation completed",
  possibleCauses: [
    {
      title: "Benign DCOM activation",
      likelihood: "high",
      explanation: "Component activation fallback",
    },
  ],
  evidence: ["Event ID 10016 logged in System channel"],
  recommendedFixes: [],
  recommendationDisposition: "no_action_required",
  queueStatus: "completed",
  lastError: null,
  incidentTitle: "DistributedCOM (Event ID 10016)",
  summary: "DCOM activation attempt fell back to alternate method",
  incidentSummary: "DCOM 10016 is likely benign platform behavior",
  confidenceReasoning: "Event is likely benign",
  limitationsAndUncertainty: "Limited context available",
};

const mockIncidents = [
  {
    id: "inc_1",
    severity: "warning",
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
    // Click on the incident dropdown to change the selected incident
    const select = screen.getByRole("combobox", { name: "Select incident to investigate" });
    fireEvent.change(select, { target: { value: "inc_1" } });
    expect(mockOnSelectIncident).toHaveBeenCalledWith("inc_1");
  });
});
