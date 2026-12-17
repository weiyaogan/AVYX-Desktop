with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src/components/Investigation/InvestigationPage.tsx', 'r') as f:
    lines = f.readlines()

# Find and replace lines 538-546 (0-indexed 537-545)
# Current:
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
# New:
#                 {currentReport.recommendedFixes.length === 0 &&
#                   !currentReport.recommendationDisposition && (
#                     <div className="section-placeholder">
#                       {isFailed
#                         ? 'Fix recommendations unavailable due to API request failure.'
#                         : 'Practical recommendations will appear here after AI analysis completes.'}
#                     </div>
#                   )}

start = 537  # 0-indexed line 538
end = 546    # 0-indexed line 547

new_lines = [
    '                {currentReport.recommendedFixes.length === 0 &&\n',
    '                  !currentReport.recommendationDisposition && (\n',
    '                    <div className="section-placeholder">\n',
    '                      {isFailed\n',
    '                        ? \'Fix recommendations unavailable due to API request failure.\'\n',
    '                        : \'Practical recommendations will appear here after AI analysis completes.\'}\n',
    '                    </div>\n',
    '                  )}\n',
]

lines[start:end] = new_lines

with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src/components/Investigation/InvestigationPage.tsx', 'w') as f:
    f.writelines(lines)

print("Updated InvestigationPage.tsx")
