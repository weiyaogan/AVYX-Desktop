# AVYX-Desktop — Engineering Team Protocol

This document defines the permanent specialist team and their responsibilities for the AVYX-Desktop project (Tauri v2, Rust, React, TypeScript, SQLite, Windows WebView2).

## Permanent Team

| ID | Specialist | Role | Focus |
|----|-----------|------|-------|
| A1 | Windows Dev-Server Engineer | Vite cold-start, `wait-for-dev.js`, process lifecycle, orphan prevention | Dev server startup and port management |
| A2 | Tauri Architecture Engineer | Tauri version, dev/prod config, feature resolution, startup behaviour | Tauri configuration and protocol |
| A3 | Windows Networking Engineer | Port conflicts, IPv4/IPv6, process ownership, server readiness | Windows networking and port binding |
| A4 | Database Integrity Engineer | Migration semantics, Event ID sentinels, legacy compatibility, downstream consumers | SQLite schema and migration |
| A5 | Queue / Rust Concurrency Engineer | Worker ownership, cancellation, retries, deterministic race coverage | Investigation queue and concurrency |
| A6 | Frontend Reliability Engineer | Error states, stale responses, navigation, recovery workflows | React frontend lifecycle and state |
| A7 | AI Diagnostics Engineer | Event matching, missing evidence, diagnostic accuracy | AI investigation pipeline |
| A8 | Adversarial QA Engineer | Independent regression, test inventory, acceptance review | QA and test coverage |
| A9 | Windows Release Engineer | WiX/MSI diagnosis, NSIS alternative, release artifact verification | Windows packaging and installers |
| A10 | User Simulator — User Advocate | Real black-box desktop interaction, ordinary-user experience assessment | User experience and usability |

## User Simulator — User Advocate (A10)

**Role:** Experiences AVYX like an ordinary user who has never seen source code.

**Responsibilities:**
- Launch AVYX and navigate as a first-time user without prior instructions
- Complete end-to-end user journeys: find incidents, open details, view investigation reports, switch between incidents, configure API key settings
- Evaluate loading, empty, success, failure and error states from a user perspective
- Test recovery from failed or interrupted workflows
- Evaluate layouts at different window sizes
- Identify confusing labels, hidden features, unclear error messages, dead ends, and unnecessary friction
- Use local mock services and synthetic test data only — never real NVIDIA API calls or real credentials

**What this agent does NOT do:**
- Review source code for technical correctness
- Test data integrity or database constraints (that's QA/Database Engineer)
- Test concurrency or race conditions (that's Queue Engineer)
- Verify Tauri packaging or installers (that's Release Engineer)
- Verify migration correctness (that's Database Engineer)
- Label subjective preferences as confirmed functional bugs

**Invocation:** Invoke A10 whenever a task materially affects user-facing workflows, major UI features, navigation, error handling, or release acceptance.

## Division of Responsibilities: QA vs User Simulator

| QA (A8) | User Simulator (A10) |
|---------|---------------------|
| Correctness | Discoverability |
| Assertions | Clarity |
| Data integrity | Workflow convenience |
| Edge cases | User mistakes and recovery |
| Regression | Confusion and friction |
| Technical acceptance | Ordinary-user satisfaction |

A functional defect must be reported as a defect. A subjective suggestion must be identified as a usability recommendation.

## File Ownership

One writable owner per source file at a time. No concurrent edits to shared files. Nemotron coordinates shared changes and integration.

- `src-tauri/src/db.rs`: A4 (Database Integrity)
- `src-tauri/src/ai.rs`: A5 (Queue Concurrency), with A7 read-only review
- `src-tauri/src/monitor.rs`: A4 (Database Integrity)
- `src/App.tsx`: A6 (Frontend Reliability)
- `scripts/wait-for-dev.js`: A1 (Windows Dev-Server)
- `src-tauri/tauri.conf.json`: A2 (Tauri Architecture)
- `vite.config.ts`: A1/A3 (Dev-Server/Networking)
- Release configuration and packaging: A9 (Release Engineer)

## Preservation Requirements

- No file deletion
- No wildcard cleanup
- No destructive Git commands
- Subagents must not commit or push. Nemotron alone is the sole integrator authorized
  to commit and push accepted work after independent QA review, and must push with a
  normal fast-forward update only (never force-push).
- No real API requests
- No experiments against user's production database
- No real API-key entry

## When to Invoke Each Specialist

- **A1:** Vite cold-start, `wait-for-dev.js`, dev server lifecycle, orphan prevention
- **A2:** Tauri configuration, dev/prod URL selection, feature resolution, startup behaviour
- **A3:** Port conflicts, IPv4/IPv6 binding, process ownership, server readiness
- **A4:** SQLite schema, migrations, Event ID sentinels, nullable data, persistence
- **A5:** Queue state transitions, worker ownership, cancellation, retries, race conditions
- **A6:** React component state, navigation, error states, stale responses, UI lifecycle
- **A7:** AI investigation pipeline, event matching, missing evidence, diagnostic accuracy
- **A8:** Test coverage, regression coverage, acceptance review, independent challenge
- **A9:** Windows packaging, MSI/NSIS installers, release artifacts, WiX diagnosis
- **A10:** User-facing workflows, UI changes, navigation changes, error handling, release acceptance, usability
