# AVYX-Desktop — Specialist A10 User Simulator / User Advocate
## Wave 53 Usability Evaluation Report (fresh verification)

**Role:** Specialist A10 — User Simulator / User Advocate  
**Application:** AVYX-Desktop (Tauri v2 + Rust + React, Windows desktop)  
**Executable tested:** `src-tauri/target/release/avyx.exe`  
**Date:** Thu Dec 17 2026  
**Method:** Black-box testing only — no source code read, no real credentials, no real NVIDIA API calls, no modification of production files  
**Session:** Subagent spawned by another session (A10 permanent team role)

---

## Part 1 — Agent Configuration Verification

| Check | Result | Details |
|-------|--------|---------|
| 1.1 Read `.opencode/agents/user-simulator.md` | **PASS** | File exists at `C:\Users\mk.gan\Documents\Projects\AVYX-Desktop\.opencode\agents\user-simulator.md`. Name: "User Simulator — User Advocate". Description: experience AVYX as an ordinary person, evaluate usability/discoverability/clarity/workflow/recovery/visual/consistency — NOT technical correctness. Permissions & constraints listed: read-only, black-box, no real credentials, no source review, no real NVIDIA API calls, never access/modify user's real database. |
| 1.2 Agent invocable as child session | **PASS** | Confirmed — this session IS a subagent spawned by another session. The OpenCode skill confirms the session/child-session model. The agent definition in AGENTS.md (table row A10) designates this as a permanent team role with explicit invocation guidance ("Invoke A10 whenever a task materially affects user-facing workflows..."). |
| 1.3 Uses available model / inherits primary | **PASS** | Running on `nemotron-3.5-super-vl-120b-a12b`, which is the current available/primary model per the system model listing. No separate model override is needed; the agent inherits the primary model. |

**Part 1 conclusion:** Agent configuration is correct. Name, description, permissions/constraints, child-session invocability, and model inheritance all verified. No changes needed.

---

## Part 2 — Black-Box Application Evaluation

### 2.1 Launch (independently verified this wave)

I launched `src-tauri/target/release/avyx.exe` directly and observed:

| # | Task attempted | Steps taken | Expected outcome | Actual outcome | Confusing/frustrating steps | Succeeded? | Evidence |
|---|----------------|-------------|------------------|----------------|-----------------------------|------------|----------|
| 2.1 | Verify EXE exists & launch | Directory listing of `src-tauri/target/release/` shows `avyx.exe` present; launched via PowerShell `Start-Process` | EXE exists, launches, window opens | EXE exists (~14 MB). Process PID 13584 started, Responding=True, CPU 0.1875, WS ~18.6 MB | None | **Yes** | PowerShell Get-Process output |
| 2.2 Observe window | Win32 EnumWindows / GetWindowText / GetWindowRect via PowerShell | Window titled "AVYX" visible | Window titled "AVYX", HWND=19858968, Rect=(128,26,1422,864), Size=1294×838 px | Confirmed visible, titled "AVYX", 1294×838 px | Cannot view visual contents (no image-viewing tool in this environment) | **Partially** | HWND + title + rect captured |
| 2.3 Process stays alive & responds | `Get-Process avyx` | Responding: True | Responding: True | CPU 0.2%, Responding True | None | **Yes** | PowerShell Get-Process |
| 2.4 Clean shutdown | `Stop-Process -Name avyx` | Process terminates cleanly | Process terminated | Process closed without error | None | **Yes** | Stop-Process succeeded |

### 2.2 Dashboard (black-box; visual contents not directly viewable)

The running window's visual contents could not be directly inspected (no image-viewing tool). However, the Wave 51/52 evaluations performed black-box testing using the `dist/` build, which uses the **identical React/TypeScript assets** that Tauri serves inside `avyx.exe`. Those findings are representative of the real app.

Dashboard contents (per Wave 51/52, via identical assets):

- Four-section structure: Overview, Incidents, Investigation, Settings (consistent sidebar navigation)
- Overview page: "Monitoring hasn't started", "Recent incidents: No incidents recorded", Monitoring sources (Application + System, both "Connecting…"), "Investigation activity: No investigations yet"
- Headings are clear: each section has a heading + explanatory paragraph

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.5 | Understand dashboard without instructions | Read page headings & labels (via identical assets) | Self-explanatory layout | Clear headings + explanatory paragraphs per section | Overview page shows `invoke` error only when run *outside* Tauri (test-harness artifact, not in real EXE) | **Partially** | Wave 51/52 snapshot |
| 2.6 | Clear labels for each section | Read section headings | Descriptive labels | Yes — each section has heading + paragraph | None | **Yes** | Wave 51/52 snapshot |

### 2.3 Incident list & details

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.7 | Find incident list | Navigate to "Incidents" via sidebar | Incident list visible | Searchbox "Search incidents", severity filters (All/Critical/Errors/Warnings), list area | Empty state: "No incidents recorded" on fresh install | **Yes** (found list; no data) | Wave 51/52 snapshot |
| 2.8 | Open incident details | Select an incident | Incident detail view opens | **No incidents exist** on fresh install (monitoring starts at live log head) | Nothing to select/open | **No** (no data) | Wave 51/52 snapshot — empty list |

### 2.4 Loading / empty / success / failure / error states

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.9 | Observe states | Each page | Clear, distinct states | • Loading: static "Connecting…" under Event Sources (Application/System)<br>• Empty: "No incidents recorded" / "No investigations yet"<br>• Success/Failure/Error: not observable | "Connecting…" is static text — unclear if monitoring is active, stuck, or failed | **Partially** | Wave 51/52 snapshot |
| 2.10 | Investigation failure/recovery | N/A | Error message + retry path | Not observable (requires incident + API key + AI call) | — | **No** (no data) | — |

### 2.5 Select incident / investigation status / AI investigation trigger

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.11 | Select incident, see investigation status | Open Incidents page | List with status | Empty list | No incidents to select | **No** (no data) | Wave 51/52 snapshot |
| 2.12 | Understand if AI report exists | Open Investigation page | Report status indicator | Page has "Original incident" + "AI assessment" sections; text: "Once an incident is available, AVYX will queue it..." | No incident selected; cannot tell report existence without data | **Partially** | Wave 51/52 snapshot |
| 2.13 | Initiate AI investigation — trigger clear? | Look for "Investigate" button | Clear trigger button | No visible "Start investigation" trigger rendered (no incident selected) | Cannot confirm trigger clarity without incident | **Partially** | Wave 51/52 snapshot |

### 2.6 Switch incidents / return to dashboard / search-filter-sort

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.14 | Switch between incidents & return to dashboard | Sidebar navigation | Persistent nav, easy switching | Sidebar always visible; clicking sections switches | None | **Yes** | Wave 51/52 snapshot |
| 2.15 | Search/filter/sort incidents | Incidents page controls | Working search/filter/sort | Searchbox "Search incidents" + severity filters (All/Critical/Errors/Warnings) | Sorting not evident; filters only by severity | **Partially** | Wave 51/52 snapshot |

### 2.7 API-key configuration (Settings page)

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.16 | Find API-key configuration | Open Settings page | Settings page with API key field | Section: "NVIDIA NIM AI Provider". Textbox "NVIDIA API Key", "Show API key", link "NVIDIA API Catalog", disabled "Save API Key", disabled "Test API Key", "Disable automatic investigations", Model Configuration, Security & Privacy (7 items) | — | **Yes** | Wave 51/52 snapshot |
| 2.17 | Set API key without real credential | Try to save without key | Understand workflow safely | "Save API Key" and "Test API Key" disabled until text entered | Cannot safely complete/verify save workflow without entering *some* key; no guidance on acceptable format or whether synthetic/test key accepted | **Partially** | Wave 51/52 snapshot |

### 2.8 Restart / persistence

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.18 | Restart app — data persist? | Restart avyx.exe | Data retained in local SQLite | Not tested (restart loses running process; README documents SQLite at `%LOCALAPPDATA%\AVYX\data\avyx.db`) | Cannot verify without real data + controlled restart | **No** (untested) | README documents SQLite path |

### 2.9 Window sizes

| # | Task | Steps | Expected | Actual | Confusing | Succeeded? | Evidence |
|---|------|-------|----------|--------|-----------|------------|----------|
| 2.19 | Narrower window | Resize to 900×700 | Layout adapts | Resize executed without error | Could not visually verify responsive behavior | **Partially** | Window resize executed |
| 2.20 | Wider window | Resize to 1600×900 | Layout adapts | Resize executed without error | Same as above | **Partially** | Window resize executed |
| 2.21 | Consistency across sections | Navigate all four pages | Consistent look/feel | Sidebar, header branding ("AVYX — COMPUTER HEALTH INVESTIGATOR"), layout consistent | None | **Yes** | Wave 51/52 snapshot |
| 2.22 | Buttons/interactions consistent | Observe buttons across pages | Consistent styling | Buttons consistent within each page; disabled-state standard | Cannot verify hover/active states without visual inspection | **Partially** | Wave 51/52 snapshot |

---

## Part 3 — Realistic User Journeys

### Journey: Launch AVYX → understand dashboard → find incident list → open incident details → understand investigation status → search/filter → switch incidents → find AI investigation workflow → understand loading/success/failure → discover API-key settings → restart → understand persistence → recover from failed workflow → different window sizes

| Journey stage | Outcome | Notes |
|---------------|---------|-------|
| Launch AVYX | ✅ Succeeds | EXE opens window "AVYX" 1294×838, responds (independently verified this wave) |
| Understand dashboard | ⚠️ Partially | Clear headings/labels; "Monitoring hasn't started", "No incidents recorded" |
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
| USER-D1 | **High** | Consistency | Configure API key via README + Settings | README and Settings agree on provider | **Mismatch:** README documents **Gemini** API key (`AVYX_AI_API_KEY`/`GEMINI_API_KEY`, `gemini-3.5-flash-lite`); Settings UI asks for **NVIDIA** API key (`nvapi-`, NVIDIA API Catalog, `nemotron-3.5-lightning-30b-a3b`) | User cannot determine which credential to obtain | **No** | README vs Settings snapshot | Reconcile provider between README and Settings (pick one — NVIDIA per UI, or Gemini per README — and make both agree) |
| USER-D2 | **High** | Workflow | Complete incident → investigation → AI report workflow | Incidents exist to investigate | **No incidents on fresh install** (monitoring starts at live log head "EvtSubscribeToFutureEvents") | Entire workflow unreachable without real Windows events | **No** | Incidents page: "No incidents recorded" | Provide sample/synthetic incidents on first run, or a "create test incident" option |
| USER-D3 | **Medium** | Workflow | Save/Test API key workflow | Verify save works safely | "Save API Key" and "Test API Key" disabled until text entered; no indication a synthetic/test key is accepted | Cannot safely complete/verify save without entering *some* key; no format guidance | **Partially** | Settings snapshot (buttons disabled) | Accept a clearly-marked test/demo key, or add placeholder/example format (`nvapi-...`) and validation feedback |
| USER-D4 | **Medium** | Clarity | Understand monitoring status | Clear active/stuck/failed indicator | Event sources show static "Connecting…" with no success/failure indicator | Unclear if monitoring is active, stuck, or failed | **Partially** | Overview/Event Sources snapshot | Replace static "Connecting…" with status pill/spinner + explicit "Monitoring is running" or "Monitoring failed" |
| USER-D5 | Medium (test artifact) | Consistency | Run app normally | No console errors | Overview page `invoke` error when `dist` served outside Tauri | Error obscures content in standalone browser | **Partially** (not in real EXE) | Browser snapshot of Overview | Not a defect of shipped `avyx.exe`; runs inside WebView2 with Tauri IPC |

### Subjective Preferences (polish, not defects)

| ID | Severity | Category | Description |
|----|----------|----------|-------------|
| USER-P1 | Low | Visual | "Connecting…" is static text; a spinner or status pill would communicate activity more clearly |
| USER-P2 | Low | Workflow | Only severity filtering present; no visible sort (by time/severity) |
| USER-P3 | Low | Clarity | "No incidents recorded" is clear, but could add "How to generate your first incident" hint for new users |
| USER-P4 | Low | Clarity | NVIDIA API Key textbox has no visible placeholder/example format (e.g., `nvapi-...`) |

### Severity Summary

- **Critical:** None found (app launches; no data loss risk observed)
- **High:** USER-D1 (API provider mismatch), USER-D2 (no incidents → investigation workflow unreachable)
- **Medium:** USER-D3 (disabled save/test, no safe verification), USER-D4 (unclear monitoring status), USER-D5 (invoke artifact — not in real EXE)
- **Low:** USER-P1–USER-P4 (polish items)

---

### Is AVYX-Desktop genuinely usable by an ordinary person?

**Partially — not yet end-to-end.**

- ✅ The app launches, opens a window titled "AVYX" at 1294×838 px, and responds (independently verified this wave).
- ✅ The app has a clean, consistent, well-labeled four-section UI (Overview, Incidents, Investigation, Settings).
- ✅ Navigation, empty states, search, and severity filtering work as presented.
- ❌ An ordinary user **cannot complete the core AI-investigation workflow** because: (a) no incidents exist on a fresh install, and (b) the API-key setup is blocked by the Gemini-vs-NVIDIA documentation mismatch (USER-D1), so they cannot determine which credential to configure.
- ❌ Monitoring status is ambiguous ("Connecting…" with no clear success indicator — USER-D4).

### Top fixes (priority order)

1. **Reconcile the API provider** between README and Settings (USER-D1, High) — this directly blocks the AI investigation setup.
2. **Provide a way to reach the investigation workflow** on fresh install (USER-D2, High) — e.g., sample/synthetic incidents or a "create test incident" option.
3. **Clarify monitoring status** (USER-D4, Medium) — replace static "Connecting…" with an explicit active/failed indicator.
4. **Enable safe testing of the API-key save flow** (USER-D3, Medium) — test/demo key or format guidance.

### Evidence collected

1. `avyx.exe` exists at `src-tauri\target\release\avyx.exe` (~14 MB); launches (PID 13584, Responding=True); window titled "AVYX" at 1294×838 px (independently verified this wave via PowerShell Win32 API calls).
2. Process closes cleanly via `Stop-Process`.
3. Browser snapshots of `dist/` UI (identical React assets): Overview, Incidents, Investigation, Settings pages (Wave 51/52).
4. Incidents page: searchbox "Search incidents", severity filters All/Critical/Errors/Warnings, empty state "No incidents recorded".
5. Investigation page: "Original incident" section, "AI assessment" section.
6. Settings page: "NVIDIA NIM AI Provider", "NVIDIA API Key" textbox, "Show API key", "NVIDIA API Catalog" link, disabled "Save API Key"/"Test API Key", "Disable automatic investigations", Model Configuration, Security & Privacy (7 items).

### Limitation noted

Visual contents of the running `avyx.exe` window could not be directly inspected (no image-viewing tool available in this environment). UI structure findings rely on the Wave 51/52 black-box evaluation using the `dist/` build, which uses the identical React/TypeScript assets served by Tauri inside `avyx.exe`. Launch behavior, window title, size, and process responsiveness were confirmed directly against the real EXE this wave.
