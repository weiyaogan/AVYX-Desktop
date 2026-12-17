with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src/components/Investigation/InvestigationPage.tsx', 'r') as f:
    lines = f.readlines()

# The corrupted section is lines 256-302 (0-indexed 255-301)
# It should be the original-incident-content section

original_incident_content = '''                  {currentReport ? (
                    <div className="original-incident-content">
                      <h4 className="original-incident-title">
                        {currentReport.incidentTitle || activeIncident?.eventName || currentReport.incidentId}
                      </h4>
                      <div className="detail-fields">
                        <div className="field">
                          <label>Event source</label>
                          <span>{currentReport.source}</span>
                        </div>
                        <div className="field">
                          <label>Event ID</label>
                          <span>{currentReport.eventId}</span>
                        </div>
                        <div className="field">
                          <label>Severity</label>
                          <span>
                            <span className={`badge severity-${currentReport.severity.toLowerCase()}`}>
                              {currentReport.severity.toUpperCase()}
                            </span>
                          </span>
                        </div>
                        <div className="field">
                          <label>Recorded time</label>
                          <span>
                            {new Date(currentReport.recordedTime).toLocaleString()}
                          </span>
                        </div>
                      </div>
                      {currentReport.summary && (
                        <div className="detail-section" style={{ marginTop: '12px' }}>
                          <span className="section-label">Captured Summary</span>
                          <div className="detail-message-box">
                            {currentReport.summary}
                          </div>
                        </div>
                      )}
                      <div className="detail-section" style={{ marginTop: '8px' }}>
                        <span className="section-label">Incident UID</span>
                        <code className="detail-code">{currentReport.incidentId}</code>
                      </div>
                    </div>
                  ) : (
                    <>
                      <div className="no-selection">
                        <div className="empty-icon" aria-hidden="true">
                          <EmptyDocIcon />
                        </div>
                        <div>
                          <strong>No incident selected</strong>
                          <p>The original Windows event and its details will be shown here.</p>
                        </div>
                      </div>
                      <div className="detail-fields">
                        <div className="field">
                          <label>Event source</label>
                          <span>—</span>
                        </div>
                        <div className="field">
                          <label>Event ID</label>
                          <span>—</span>
                        </div>
                        <div className="field">
                          <label>Severity</label>
                          <span>—</span>
                        </div>
                        <div className="field">
                          <label>Recorded time</label>
                          <span>—</span>
                        </div>
                      </div>
                    </>
                  )}'''

# Replace lines 256-302 (0-indexed 255-301)
# Line 255 (0-indexed) is "            <div className="report-card-body">"
# Line 301 (0-indexed) is the corrupted "</div>\n          </section>"
# We need to replace from line 256 to line 302

start = 255  # 0-indexed, after report-card-body
end = 302    # 0-indexed, after the corrupted closing

new_lines = lines[:start] + [original_incident_content + '\n'] + lines[end:]

with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src/components/Investigation/InvestigationPage.tsx', 'w') as f:
    f.writelines(new_lines)

print("Restored original-incident-content section")
