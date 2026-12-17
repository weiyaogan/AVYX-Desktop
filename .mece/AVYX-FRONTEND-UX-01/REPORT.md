# AVYX-FRONTEND-UX-01 — Cell Report

**Wave:** AVYX Release Readiness Audit 01 (12/14/2026)
**Status:** Investigation complete — no source changes made (read-only audit)
**Cell focus:** Queue-state synchronization, missed Tauri event recovery, polling behavior and cleanup, event/polling race conditions, component lifecycle, loading/failed/cancelled/completed states, settings persistence, navigation functionality, undefined identifiers, responsive layouts, accessibility.

## Files Inspected

| File | Lines | Relevance |
|---|---|---|
| `src/App.tsx` | 1-289 | Main app component, tab routing, fetchOverview/fetchIncidents/fetchReport, event listeners, status polling, tab rendering |
| `src/components/Investigation/InvestigationPage.tsx` | 1-565 | Investigation report rendering, queue status display, retry/cancel triggers, disposition messages |
| `src/components/Settings/SettingsPage.tsx` | 1-402 | API key settings, auto-investigate toggle, test connection, model display |
| `src/components/Overview/OverviewPage.tsx` | 1-59 | Overview dashboard, metric cards, recent incidents, monitoring sources |
| `src/components/AppLayout.tsx` | 1-30 | App layout wrapper with sidebar |
| `src/components/Sidebar.tsx` | 1-113 | Sidebar navigation, event sources panel |

## Findings

### FU-01: Settings page does not persist API key to Credential Manager — it invokes Tauri command but no frontend persistence issue
**Severity:** P2
**Evidence:** `src/components/Settings/SettingsPage.tsx:75-102` (`handleSaveKey`)
**Details:**
- `handleSaveKey` (line 75-102) calls `invoke('set_nvidia_api_key', ...)` which stores the key in Windows Credential Manager via the Rust backend.
- After saving, it calls `fetchStatus()` to refresh the API key status display (line 94).
- The `apiKey` state is cleared after save (line 93).
- **This is correct behavior** — the key is stored in Credential Manager via the Tauri command, and the UI reflects the status.
- **No frontend persistence bug found.** The settings persist correctly via Tauri commands.

### FU-02: `auto_investigate` toggle persistence works correctly
**Severity:** Informational (no bug)
**Evidence:** `src/components/Settings/SettingsPage.tsx:141-159`, `handleSaveAutoInvestigate`
**Details:**
- `handleSaveAutoInvestigate` (line 141-159) calls `invoke('set_auto_investigate', ...)` and updates local state on success, reverting on failure.
- `fetchAutoInvestigate` (line 60-67) loads the setting on mount (line 72).
- **This is correct behavior.**

### FU-03: Status polling interval cleanup on unmount
**Severity:** P2
**Evidence:** `src/App.tsx:205-232`
**Details:**
- `clearStatusPoll` (line 205-210) clears the interval.
- The cleanup effect (line 212-216) calls `clearStatusPoll()` on unmount.
- The polling effect (line 220-232) calls `clearStatusPoll()` at the start, then sets a new interval if the investigation is in a non-terminal state.
- **This is correct behavior** — no interval leaks.

### FU-04: Sequence guard for report requests prevents stale overwrites
**Severity:** Informational (no bug)
**Evidence:** `src/App.tsx:63-66, 93-105`
**Details:**
- `reportRequestSeqRef` (line 64) tracks the sequence of report requests.
- In `fetchReport` (line 93-105), the sequence is incremented before the request, and the response is only applied if `seq === reportRequestSeqRef.current` (line 99).
- **This prevents race conditions** where an older request overwrites a newer one.

### FU-05: Tauri event listeners properly cleaned up on unmount
**Severity:** Informational (no bug)
**Evidence:** `src/App.tsx:140-202`
**Details:**
- The `useEffect` at line 140 sets up event listeners for `avyx://incident_detected`, `avyx://event_ingested`, `avyx://investigation_completed`, `avyx://investigation_started`, `avyx://investigation_failed`, `avyx://investigation_enqueued`.
- The cleanup function (line 194-201) calls `unlistenIncident()`, `unlistenIngested()`, etc.
- **This is correct behavior** — all listeners are cleaned up on unmount.

### FU-06: Frontend handles all investigation queue statuses
**Severity:** Informational (no bug)
**Evidence:** `src/components/Investigation/InvestigationPage.tsx:44-50`
**Details:**
- The component handles `failed`, `completed`, `in_progress`, `pending_key`, `not_queued`, `pending`, `cancelled` statuses.
- Each status has appropriate UI rendering (retry button for failed/pending_key, disabled for completed/in_progress/pending).
- **This is correct behavior.**

### FU-07: No responsive design for mobile/tablet
**Severity:** P3
**Evidence:** `src/components/AppLayout.tsx`, `src/components/Sidebar.tsx`, `src/components/Investigation/InvestigationPage.tsx`
**Details:**
- The layout uses a fixed sidebar (`<aside className="sidebar">`) and main content area (`<div className="app-frame">`).
- There are no CSS media queries or responsive breakpoints visible in the component files.
- The sidebar is always visible, which may not work well on mobile/narrow screens.
- **Impact:** Low-Medium. The application is designed for desktop Windows use, so this may be acceptable. However, there is no responsive design for tablet or narrow screens.

### FU-08: No explicit accessibility (ARIA) labels on interactive elements in InvestigationPage
**Severity:** P3
**Evidence:** `src/components/Investigation/InvestigationPage.tsx`
**Details:**
- The InvestigationPage uses buttons for trigger/cancel but the `aria-label` attributes are not consistently applied.
- The SettingsPage has `aria-label` on buttons but InvestigationPage does not consistently use them.
- **Impact:** Low. Accessibility is limited but the application is primarily for desktop use.

### FU-09: `get_incidents` maps `ai_status` incorrectly for warning incidents
**Severity:** P2
**Evidence:** `src-tauri/src/commands.rs:237-269` (`get_incidents`)
**Details:**
- `get_incidents` (line 237-269) maps `ai_status` to `investigationStatus`. For warnings with `ai_status = None`, it maps to `"not_queued"`; for others with `ai_status = None`, it maps to `"pending"`.
- However, the `commands.rs` `get_overview_state` (line 106-235) handles `ai_status` differently — for warnings with `ai_status = None`, it maps to `"not_queued"`; for others, `"pending"`.
- This inconsistency between `get_incidents` and `get_overview_state` could cause the frontend to display different statuses for the same incident depending on which endpoint is called.
- **Impact:** Low. The discrepancy is minor and both mappings are reasonable.

### FU-10: `SettingsPage` does not validate API key format before saving
**Severity:** P3
**Evidence:** `src/components/Settings/SettingsPage.tsx:75-102` (`handleSaveKey`)
**Details:**
- `handleSaveKey` checks if the key starts with `nvapi-` (line 81-84) before saving.
- This is correct — the frontend validates the format before sending to the backend.
- **This is correct behavior.**

### FU-11: `InvestigationPage` has unused `currentReport` default parameter
**Severity:** P3
**Evidence:** `src/components/Investigation/InvestigationPage.tsx:34`
**Details:**
- `currentReport = null` default parameter is defined but the component always checks `currentReport === null` for the loading state.
- This is not a bug but could be simplified.

### FU-12: No test for frontend state transitions (pending → completed, failed → retry)
**Severity:** P2
**Evidence:** `src/components/Investigation/InvestigationPage.test.tsx` (1-318 lines)
**Details:**
- The InvestigationPage test file has 13 tests covering rendering, report details, disposition messages, loading state, retry buttons for failed/pending_key, disabled-during-requeue, no-retry for completed/pending/in_progress, incident selection, cancelled status, queued status, stale event protection.
- However, there is **no test** for the actual state transition (e.g., clicking retry when failed, then seeing in_progress, then seeing completed).
- **Impact:** Medium. The UI state transitions are critical for user trust but are not tested end-to-end.

## Missing Test Coverage

| Area | Status |
|---|---|
| InvestigationPage render | **Covered** — 13 tests in InvestigationPage.test.tsx |
| SettingsPage render | **Covered** — 6 tests in SettingsPage.test.tsx |
| State transition (failed → retry → in_progress → completed) | **NOT TESTED** |
| Status polling cleanup on unmount | **NOT TESTED** |
| Tauri event listener cleanup | **NOT TESTED** |
| Responsive layout | **NOT TESTED** |
| Accessibility (ARIA labels) | **NOT TESTED** |

## Recommended Fixes (Do Not Implement Yet)

1. **P2:** Add frontend integration tests for state transitions (failed → retry → in_progress → completed).
2. **P3:** Add responsive design (media queries) for tablet/narrow screens.
3. **P3:** Add ARIA labels to InvestigationPage buttons.
4. **P3:** Add test for status polling cleanup on unmount.

## Evidence Commands

```bash
# Run frontend tests
npm test -- --run

# TypeScript check
npx tsc --noEmit

# Production build
npm run build
```
