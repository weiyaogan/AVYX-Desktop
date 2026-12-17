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

  // Regression tests for AVYX-INVESTIGATION-NAVIGATION-FIX-36
  // Verify that clicking View AI Investigation navigates to the correct incident,
  // not always the first one.

  it("opens the second incident when View AI Investigation is clicked on the second incident", () => {
    render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // Click on the second incident row (Service Control Manager / inc_2)
    const serviceRows = screen.getAllByText("Service Control Manager");
    fireEvent.click(serviceRows[0]);
    // Then click View AI Investigation
    const viewButton = screen.getByRole("button", { name: "View AI Investigation →" });
    fireEvent.click(viewButton);
    expect(mockOnNavigateToInvestigation).toHaveBeenCalledWith("inc_2");
  });

  it("opens the third incident when View AI Investigation is clicked on the third incident", () => {
    render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // Click on the third incident row (DistributedCOM / inc_3)
    const dcomRows = screen.getAllByText("DistributedCOM");
    fireEvent.click(dcomRows[0]);
    // Then click View AI Investigation
    const viewButton = screen.getByRole("button", { name: "View AI Investigation →" });
    fireEvent.click(viewButton);
    expect(mockOnNavigateToInvestigation).toHaveBeenCalledWith("inc_3");
  });

  it("opens the first incident when View AI Investigation is clicked on the first incident", () => {
    render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // Click on the first incident row (Application Error / inc_1)
    const appErrorRows = screen.getAllByText("Application Error");
    fireEvent.click(appErrorRows[0]);
    // Then click View AI Investigation
    const viewButton = screen.getByRole("button", { name: "View AI Investigation →" });
    fireEvent.click(viewButton);
    expect(mockOnNavigateToInvestigation).toHaveBeenCalledWith("inc_1");
  });

  it("preserves the selected incident when filtering the list", () => {
    render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // First select the second incident (Service Control Manager / inc_2)
    const serviceRows = screen.getAllByText("Service Control Manager");
    fireEvent.click(serviceRows[0]);
    expect(mockOnSelectIncident).toHaveBeenCalledWith("inc_2");

    // Now apply the "Warnings" filter - this filters out inc_2 (error) but
    // the selected incident should still be inc_2
    const warningsButton = screen.getByRole("button", { name: "Warnings" });
    fireEvent.click(warningsButton);

    // Click View AI Investigation - should still use inc_2, not fall back to first visible
    const viewButton = screen.getByRole("button", { name: "View AI Investigation →" });
    fireEvent.click(viewButton);
    expect(mockOnNavigateToInvestigation).toHaveBeenCalledWith("inc_2");
  });

  it("displays the correct incident UID in the details panel matching the selected incident", () => {
    render(
      <IncidentsPage
        incidents={mockIncidents}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // Click on the third incident
    const dcomRows = screen.getAllByText("DistributedCOM");
    fireEvent.click(dcomRows[0]);
    // The details panel should show inc_3's UID
    expect(screen.getByText("inc_3")).toBeInTheDocument();
  });

  it("handles missing investigation data gracefully", () => {
    render(
      <IncidentsPage
        incidents={[]}
        isMonitoringConnected={true}
        onSelectIncidentId={mockOnSelectIncident}
        onNavigateToInvestigation={mockOnNavigateToInvestigation}
        onTriggerInvestigation={mockOnTriggerInvestigation}
      />,
    );
    // No incidents - should show empty state, no View AI Investigation button
    expect(screen.getByText("No incidents recorded")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "View AI Investigation →" })).not.toBeInTheDocument();
  });
});
