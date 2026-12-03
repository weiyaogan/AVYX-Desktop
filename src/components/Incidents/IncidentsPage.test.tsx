import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, fireEvent } from "@testing-library/react";
import { IncidentsPage } from "./IncidentsPage";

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

const mockOnSelectIncident = vi.fn();
const mockOnNavigateToInvestigation = vi.fn();
const mockOnTriggerInvestigation = vi.fn();

describe("IncidentsPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("renders the incidents page header", () => {
    render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByRole("heading", { name: "Incidents" })).toBeInTheDocument();
  });

  it("renders incident rows", () => {
    const { container } = render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    const rows = container.querySelectorAll(".incident-row");
    expect(rows.length).toBe(3);
  });

  it("displays incident event names", () => {
    const { container } = render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(container.textContent).toContain("Application Error");
    expect(container.textContent).toContain("Service Control Manager");
    expect(container.textContent).toContain("DistributedCOM");
  });

  it("displays severity badges", () => {
    const { container } = render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(container.querySelector(".badge.severity-critical")).toBeInTheDocument();
    expect(container.querySelector(".badge.severity-error")).toBeInTheDocument();
    expect(container.querySelector(".badge.severity-warning")).toBeInTheDocument();
  });

  it("displays empty state when no incidents", () => {
    render(
      <IncidentsPage
        incidents={[]}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    expect(screen.getByText("No incidents recorded")).toBeInTheDocument();
  });

  it("filters incidents by severity", () => {
    const { container } = render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // Click "Errors" filter
    const errorsButton = screen.getByRole("button", { name: "Errors" });
    fireEvent.click(errorsButton);
    // Should only show error incidents
    expect(container.textContent).toContain("Service Control Manager");
    // Should NOT show Application Error (critical) or DistributedCOM (warning)
    const rows = container.querySelectorAll(".incident-row");
    expect(rows.length).toBe(1);
  });

  it("calls onSelectIncidentId when incident is clicked", () => {
    render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // Click on the event-name span of the first incident row
    const eventNameSpans = screen.getAllByText("Application Error");
    // Click the first one (in the incident row)
    fireEvent.click(eventNameSpans[0]);
    expect(mockOnSelectIncident).toHaveBeenCalledWith("inc_1");
  });

  it("calls onTriggerInvestigation when Run AI Investigation is clicked", () => {
    render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // First select the DistributedCOM incident (severity: warning, status: not_queued)
    // This incident has "not_queued" status, so it will show "Run AI Investigation" button
    const eventNameSpans = screen.getAllByText("DistributedCOM");
    fireEvent.click(eventNameSpans[0]);
    // Then click Run AI Investigation
    const runButton = screen.getByRole("button", { name: "Run AI Investigation" });
    fireEvent.click(runButton);
    expect(mockOnTriggerInvestigation).toHaveBeenCalledWith("inc_3");
  });
});
