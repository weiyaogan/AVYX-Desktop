with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src/components/Investigation/InvestigationPage.tsx', 'r') as f:
    lines = f.readlines()

# Lines 256-302 (0-indexed 255-301) are now corrupted
# We need to restore the original-incident-content section and fix the recommended fixes section

# Find where the corrupted block starts and ends
# Looking for: "            {currentReport ? (" at line 256 and the matching close
# The corrupted section replaced lines 256-292 (0-indexed 255-291)

# Let's find the boundary: line 255 is "            <div className="report-card-body">"
# Line 256 (0-indexed) starts the corrupted block
# We need to find where it ends - look for "</div>\n          </section>" after line 256

start_idx = None
end_idx = None

for i, line in enumerate(lines):
    if i >= 254 and '<div className="report-card-body">' in line:
        start_idx = i + 1  # The line after report-card-body
        break

if start_idx is None:
    print("Could not find start_idx")
else:
    # Find the end - look for the matching closing of the section
    # After the corrupted block, we expect "</div>\n          </section>"
    for i in range(start_idx, len(lines)):
        if '</div>' in lines[i] and '</section>' in lines[i+1] if i+1 < len(lines) else False:
            end_idx = i + 1
            break

    print(f"start_idx: {start_idx}, end_idx: {end_idx}")

    # Reconstruct the original-incident-content section
    original_content = '''                  {currentReport ? (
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
                  )}
'''

    # Replace lines start_idx to end_idx (or to line 301 which is the corrupted </div>\n          </section>)
    # Find where the corrupted section ends - it should be at line 301 (0-indexed) which is "</div>\n          </section>"
    # Let's find it by looking for the pattern after the corrupted content
    actual_end = None
    for i in range(start_idx, len(lines)):
        if i > start_idx and lines[i].strip() == '</div>' and i+1 < len(lines) and lines[i+1].strip() == '</section>':
            # But we need to make sure this is the right section - check if previous lines have the corrupted content
            if i - start_idx > 10:  # Make sure there's substantial content between
                actual_end = i + 1
                break

    if actual_end is None:
        # Fallback: use line 301 (0-indexed 300) which was the original end
        actual_end = 301

    print(f"Replacing lines {start_idx+1} to {actual_end}")

    new_lines = lines[:start_idx] + [original_content] + lines[actual_end:]

    with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src/components/Investigation/InvestigationPage.tsx', 'w') as f:
        f.writelines(new_lines)

    print("Restored original-incident-content section")
