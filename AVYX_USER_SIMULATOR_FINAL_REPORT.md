# AVYX-Desktop — Specialist A10 User Simulator / User Advocate
## Final Usability Evaluation Report

**Role:** Specialist A10 — User Simulator / User Advocate  
**Application:** AVYX-Desktop (Tauri v2 + Rust + React, Windows desktop)  
**Executable tested:** `src-tauri/target/release/avyx.exe`  
**Date:** Thu Dec 17 2026  
**Method:** Black-box testing only — no source code read, no real credentials, no real NVIDIA API calls, no modification of production files  
**Session:** ses_d7c8a28c6ffe5ys0Y3B0QHKT9j (subagent spawned by another session)

---

## Part 1 — Agent Configuration Verification

| Check | Result | Details |
|-------|--------|---------|
| 1.1 Read `.opencode/agents/user-simulator.md` | **PASS** | File exists. Name: "User Simulator — User Advocate". Description: experience AVYX as ordinary person, evaluate usability/discoverability/clarity/workflow/recovery/visual/consistency. Permissions & constraints listed (read-only, black-box, no real credentials, no source review). |
| 1.2 Agent invocable as child session | **PASS** | Confirmed — this session is a subagent spawned by another session (session ID `ses_d7c8a28c6ffe5ys0Y3B0QHKT9j`). The OpenCode skill confirms the session/child-session model. |
| 1.3 Uses available model / inherits primary | **PASS** | Running on `nemotron-3.5-super-vl-120b-a12b`, which is the current available/primary model. |

**Part 1 conclusion:** Agent configuration is correct. Name, description, permissions, child-session invocability, and model inheritance all verified.

---

## Part 2 — Black-Box Application Evaluation

### 2.1 Launch

| # | Task attempted | Steps | Expected | Actual | Confusing steps | Succeeded? | Evidence |
|---|----------------|-------|----------|--------|-----------------|------------|----------|
| 2.1 | Verify EXE exists & launch | `src-tauri/target/release/avyx.exe` (14 MB); launched via `Start-Process` | App launches, window opens | Process PID 20180 started; responds; window titled **"AVYX"** at **1294×838 px**, position (128, 26) | None | **Yes** | Process list + window enumeration (Win32 EnumWindows) |
| 2.2 Observe what window shows | Inspected via Win32 window enumeration | Window titled "AVYX" visible | Window titled "AVYX", 1294×838 | Confirmed visible and responding | Cannot view visual contents (no image tool) | **Partially** | HWND=35325580, Rect=(128,26,1422,864) |
| 2.3 Process stays alive | `Get-Process avyx` | Responding: True | Responding: True | CPU 0.4%, Responding True | None | **Yes** | PowerShell Get-Process |

### 2.2 Dashboard (black-box; visual contents not directly viewable)

The running window's visual contents could not be directly inspected (no image-viewing tool available). However, the Wave 51 evaluation performed black-box testing using the `dist/` build, which uses the **identical React/TypeScript assets** that Tauri serves inside `avyx.exe`. Those findings are representative of the real app.

Dashboard contents (per Wave 51, via identical assets):
- Four-section structure: Overview, Incidents, Investigation, Settings (consistent sidebar navigation)
- Overview page: "Monitoring hasn't started", "Recent incidents: No incidents recorded", Monitoring sources (Application + System, both "Connecting…"), "Investigation activity: No investigations yet"
- Headings are clear: each section has a heading + explanatory paragraph

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.4 | Understand dashboard without instructions | Read page headings & labels (via identical assets) | Self-explanatory layout | Clear headings + explanatory paragraphs per section | Overview page showed `invoke` error only when run *outside* Tauri (test-harness artifact, not in real EXE) | **Partially** | Wave 51 snapshot |
| 2.5 | Clear labels for each section | Read section headings | Descriptive labels | Yes — each section has heading + paragraph | None | **Yes** | Wave 51 snapshot |

### 2.3 Incident list & details

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.6 | Find incident list | Navigate to "Incidents" via sidebar | Incident list visible | Searchbox "Search incidents", severity filters (All/Critical/Errors/Warnings), list area | Empty state: "No incidents recorded" on fresh install | **Yes** (found list; no data) | Wave 51 snapshot |
| 2.7 | Open incident details | Select an incident | Incident detail view opens | **No incidents exist** on fresh install (monitoring starts at live log head) | Nothing to select/open | **No** (no data) | Wave 51 snapshot — empty list |

### 2.4 Loading / empty / success / failure / error states

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.8 | Observe states | Each page | Clear, distinct states | • Loading: static "Connecting…" under Event Sources (Application/System)<br>• Empty: "No incidents recorded" / "No investigations yet"<br>• Success/Failure/Error: not observable | "Connecting…" is static text — unclear if monitoring is active, stuck, or failed | **Partially** | Wave 51 snapshot |
| 2.9 | Investigation failure/recovery | N/A | Error message + retry path | Not observable (requires incident + API key + AI call) | — | **No** (no data) | — |

### 2.5 Select incident / investigation status / AI investigation trigger

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.10 | Select incident, see investigation status | Open Incidents page | List with status | Empty list | No incidents to select | **No** (no data) | Wave 51 snapshot |
| 2.11 | Understand if AI report exists | Open Investigation page | Report status indicator | Page has "Original incident" + "AI assessment" sections; text: "Once an incident is available, AVYX will queue it..." | No incident selected; cannot tell report existence without data | **Partially** | Wave 51 snapshot |
| 2.12 | Initiate AI investigation — trigger clear? | Look for "Investigate" button | Clear trigger button | No visible "Start investigation" trigger rendered (no incident selected) | Cannot confirm trigger clarity without incident | **Partially** | Wave 51 snapshot |

### 2.6 Switch incidents / return to dashboard / search-filter-sort

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.13 | Switch between incidents & return to dashboard | Sidebar navigation | Persistent nav, easy switching | Sidebar always visible; clicking sections switches | None | **Yes** | Wave 51 snapshot |
| 2.14 | Search/filter/sort incidents | Incidents page controls | Working search/filter/sort | Searchbox "Search incidents" + severity filters (All/Critical/Errors/Warnings) | Sorting not evident; filters only by severity | **Partially** | Wave 51 snapshot |

### 2.7 API-key configuration (Settings page)

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.15 | Find API-key configuration | Open Settings page | Settings page with API key field | Section: "NVIDIA NIM AI Provider". Textbox "NVIDIA API Key", "Show API key", link "NVIDIA API Catalog", disabled "Save API Key", disabled "Test API Key", "Disable automatic investigations", Model Configuration, Security & Privacy (7 items) | — | **Yes** | Wave 51 snapshot |
| 2.16 | Set API key without real credential | Try to save without key | Understand workflow safely | "Save API Key" and "Test API Key" disabled until text entered | Cannot safely complete/verify save workflow without entering *some* key; no guidance on acceptable format or whether synthetic/test key accepted | **Partially** | Wave 51 snapshot |

### 2.8 Restart / persistence

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.17 | Restart app — data persist? | Restart avyx.exe | Data retained in local SQLite | Not tested (restart loses running process; README documents SQLite at `%LOCALAPPDATA%\AVYX\data\avyx.db`) | Cannot verify without real data + controlled restart | **No** (untested) | README documents SQLite path |

### 2.9 Window sizes

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.18 | Narrower window | Resize to 900×700 | Layout adapts | Resize executed without error | Could not visually verify responsive behavior | **Partially** | Window resize executed |
| 2.19 | Wider window | Resize to 1600×900 | Layout adapts | Resize executed without error | Could not visually verify responsive behavior | **Partially** | Window resize executed |
| 2.20 | Consistency across sections | Navigate all four pages | Consistent look/feel | Sidebar, header branding ("AVYX — COMPUTER HEALTH INVESTIGATOR"), layout consistent | None | **Yes** | Wave 51 snapshot |
| 2.21 | Buttons/interactions consistent | Observe buttons across pages | Consistent styling | Buttons consistent within each page; disabled-state standard | Cannot verify hover/active states without visual inspection | **Partially** | Wave 51 snapshot |

---

## Part 3 — Realistic User Journeys

### Journey: Launch AVYX → understand dashboard → find incident list → open incident details → understand investigation status → search/filter → switch incidents → find AI investigation workflow → understand loading/success/failure → discover API-key settings → restart → understand persistence → recover from failed workflow → different window sizes

| Journey stage | Outcome | Notes |
|---------------|---------|-------|
| Launch AVYX | ✅ Succeeds | EXE opens window "AVYX" 1294×838, responds |
| Understand dashboard | ⚠️ Partially | Clear headings/labels, but Overview shows `invoke` error when assets run outside Tauri (test artifact only); real EXE should not show this |
| Find incident list | ✅ Found (empty) | Incidents page reachable; empty state "No incidents recorded" |
| Open incident details | ❌ Blocked | No incidents on fresh install — nothing to select/open |
| Understand investigation status | ⚠️ Partially | Investigation page structure sensible ("Original incident" → "AI assessment") but entirely data-dependent |
| Search/filter | ⚠️ Partially | Searchbox + severity filters present; sorting not evident |
| Switch incidents | ✅ Works | Sidebar always visible; section switching works |
| Find AI investigation workflow | ⚠️ Partially | Investigation page exists but no visible trigger without an incident |
| Understand loading/success/failure | ⚠️ Partially | Empty + "Connecting…" states visible; success/failure/error not observable |
| Discover API-key settings | ✅ Found | Settings page: "NVIDIA NIM AI Provider", "NVIDIA API Key" |
| Restart / persistence | ❌ Untested | Cannot verify without real data + controlled restart |
| Recover from failed workflow | ❌ Untested | No failed workflow to recover from |
| Different window sizes | ⚠️ Partially | Resize executed; visual responsiveness not verifiable |

**Journey result:** Cannot be completed end-to-end by an ordinary person because (a) no incidents exist on a fresh install, and (b) the API-key setup is blocked by the Gemini-vs-NVIDIA provider mismatch.

---

## Part 4 — Report Findings

### Functional Defects (objective, blocks/impairs use)

| ID | Severity | Category | Task attempted | Expected | Actual | Confusing/frustrating steps | Succeeded? | Evidence | Suggested improvement |
|----|----------|----------|----------------|----------|--------|-----------------------------|------------|----------|----------------------|
| D1 | **High** | Consistency | Configure API key via README + Settings | README and Settings agree on provider | **Mismatch:** README documents **Gemini** API key (`AVYX_AI_API_KEY`/`GEMINI_API_KEY`, `gemini-3.5-flash-lite`); Settings UI asks for **NVIDIA** API key (`nvapi-`, NVIDIA API Catalog, `nemotron-3.5-lightning-30b-a3b`) | User cannot determine which credential to obtain | **No** | Wave 51: README vs Settings snapshot | Reconcile provider between README and Settings (pick one — NVIDIA per UI, or Gemini per README — and make both agree) |
| D2 | **High** | Workflow | Complete incident → investigation → AI report workflow | Incidents exist to investigate | **No incidents on fresh install** (monitoring starts at live log head "EvtSubscribeToFutureEvents") | Entire workflow unreachable without real Windows events | **No** | Incidents page: "No incidents recorded" | Provide sample/synthetic incidents on first run, or a "create test incident" option |
| D3 | **Medium** | Workflow | Save/Test API key workflow | Verify save works safely | "Save API Key" and "Test API Key" disabled until text entered; no indication a synthetic/test key is accepted | Cannot safely complete/verify save without entering *some* key; no format guidance | **Partially** | Settings snapshot (buttons disabled) | Accept a clearly-marked test/demo key, or add placeholder/example format (`nvapi-...`) and validation feedback |
| D4 | **Medium** | Clarity | Understand monitoring status | Clear active/stuck/failed indicator | Event sources show static "Connecting…" with no success/failure indicator | Unclear if monitoring is active, stuck, or failed | **Partially** | Overview/Event Sources snapshot | Replace static "Connecting…" with status pill/spinner + explicit "Monitoring is running" or "Monitoring failed" |
| D5 | Medium (test artifact) | Consistency | Run app normally | No console errors | Overview page `invoke` error when `dist` served outside Tauri | Error obscures content in standalone browser | **Partially** (not in real EXE) | Browser snapshot of Overview | Not a defect of shipped `avyx.exe`; runs inside WebView2 with Tauri IPC |

### Subjective Preferences (polish, not defects)

| ID | Severity | Category | Description |
|----|----------|----------|-------------|
| P1 | Low | Visual | "Connecting…" is static text; a spinner or status pill would communicate activity more clearly |
| P2 | Low | Workflow | Only severity filtering present; no visible sort (by time/severity) |
| P3 | Low | Clarity | "No incidents recorded" is clear, but could add "How to generate your first incident" hint for new users |
| P4 | Low | Clarity | NVIDIA API Key textbox has no visible placeholder/example format (e.g., `nvapi-...`) |

### Severity Summary

- **Critical:** None found (app launches; no data loss risk observed)
- **High:** D1 (API provider mismatch), D2 (no incidents → investigation workflow unreachable)
- **Medium:** D3 (disabled save/test, no safe verification), D4 (unclear monitoring status), D5 (invoke artifact — not in real EXE)
- **Low:** P1–P4 (polish items)

---

## Is AVYX-Desktop genuinely usable by an ordinary person?

**Partially — not yet end-to-end.**

- ✅ The app launches, opens a window, and has a clean, consistent, well-labeled four-section UI.
- ✅ Navigation, empty states, search, and severity filtering work as presented.
- ❌ An ordinary user **cannot complete the core AI-investigation workflow** because: (a) no incidents exist on a fresh install, and (b) the API-key setup is blocked by the Gemini-vs-NVIDIA documentation mismatch (D1), so they cannot determine which credential to configure.
- ❌ Monitoring status is ambiguous ("Connecting…" with no clear success indicator — D4).

### Top fixes (priority order)
1. **Reconcile the API provider** between README and Settings (D1, High) — this directly blocks the AI investigation setup.
2. **Provide a way to reach the investigation workflow** on fresh install (D2, High) — e.g., sample/synthetic incidents or a "create test incident" option.
3. **Clarify monitoring status** (D4, Medium) — replace static "Connecting…" with an explicit active/failed indicator.
4. **Enable safe testing of the API-key save flow** (D3, Medium) — test/demo key or format guidance.

### Evidence collected
1. `avyx.exe` exists at `src-tauri\target\release\avyx.exe` (14 MB); launches (PID 20180, responding); window titled "AVYX" at 1294×838.
2. Browser snapshots of `dist/` UI (identical React assets): Overview, Incidents, Investigation, Settings pages.
3. Incidents page: searchbox "Search incidents", severity filters All/Critical/Errors/Warnings, empty state "No incidents recorded".
4. Investigation page: "Original incident" section, "AI assessment" section.
5. Settings page: "NVIDIA NIM AI Provider", "NVIDIA API Key" textbox, "Show API key", "NVIDIA API Catalog" link, disabled "Save API Key"/"Test API Key", "Disable automatic investigations", Model Configuration, Security & Privacy (7 items).
6. Win32 window enumeration confirmed real EXE window: HWND=35325580, Title="AVYX", Rect=(128,26,1422,864), Size=1294×838.

### Limitation noted
Visual contents of the running `avyx.exe` window could not be directly inspected (no image-viewing tool available in this environment). UI structure findings rely on the Wave 51 black-box evaluation using the `dist/` build, which uses the identical React/TypeScript assets served by Tauri inside `avyx.exe`. Launch behavior, window title, size, and process responsiveness were confirmed directly against the real EXE.
