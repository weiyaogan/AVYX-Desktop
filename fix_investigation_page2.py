with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src/components/Investigation/InvestigationPage.tsx', 'r') as f:
    lines = f.readlines()

# Replace lines 535-555 (0-indexed 534-554)
# Current block:
#             {currentReport ? (
#               <>
#                 {renderRecommendedFixes()}
#                 {currentReport.recommendedFixes.length === 0 && (
#                   <div className="section-placeholder">
#                     {isFailed
#                       ? 'Fix recommendations unavailable due to API request failure.'
#                       : currentReport.queueStatus === 'completed' &&
#                         currentReport.recommendationDisposition === 'no_action_required'
#                       ? 'No action required. This incident does not require remediation based on the available evidence.'
#                       : 'Practical recommendations will appear here after AI analysis completes.'}
#                   </div>
#                 )}
#               </>
#             ) : (
#               <div className="section-placeholder">
#                 {isFailed
#                   ? 'Fix recommendations unavailable due to API request failure.'
#                   : 'Practical recommendations will appear here after AI analysis completes.'}
#               </div>
#             )}

new_block = '''            {currentReport ? (
              <>
                {renderRecommendedFixes()}
              </>
            ) : (
              <div className="section-placeholder">
                {isFailed
                  ? 'Fix recommendations unavailable due to API request failure.'
                  : 'Practical recommendations will appear here after AI analysis completes.'}
              </div>
            )}'''

# Find start and end
start = None
end = None
for i, line in enumerate(lines):
    if '{currentReport ? (' in line and start is None:
        start = i
    if start is not None and '            )}' in line and i > start:
        end = i + 1
        break

if start is not None and end is not None:
    lines[start:end] = [new_block + '\n']
    with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src/components/Investigation/InvestigationPage.tsx', 'w') as f:
        f.writelines(lines)
    print(f"Replaced lines {start+1}-{end}")
else:
    print(f"Could not find block: start={start}, end={end}")
