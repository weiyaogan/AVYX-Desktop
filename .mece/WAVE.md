## Wave: AVYX Release Readiness Audit 01 (12/14/2026)

## Cells
- `AVYX-QUEUE-STORAGE-01` — Backend: queue state transitions, cancellation/finalization races, atomic claiming, stale worker recovery, lease management, DB transactions, SQLite error handling, event emission vs persisted state, duplicate/lost investigations, failure handling and retry behavior.
- `AVYX-AI-SECURITY-01` — Backend: NVIDIA endpoint and request structure, response parsing, authentication and credential storage, API key redaction, HTTP timeouts, fallback models, retry behavior, cancellation during inference, mock-server test coverage, unsafe AI output assumptions.
- `AVYX-FRONTEND-UX-01` — Frontend: queue-state synchronization, missed Tauri event recovery, polling behavior and cleanup, event/polling race conditions, component lifecycle, loading/failed/cancelled/completed states, settings persistence, navigation functionality, undefined identifiers, responsive layouts, accessibility.
- `AVYX-WINDOWS-INTEGRATION-01` — Windows: Tauri plugin init order, single-instance behavior, custom protocol config, dev vs prod frontend loading, resource paths, Windows filesystem paths/permissions, Credential Manager boundaries, MSI/NSIS config consistency, install/launch/uninstall assumptions, release build reproducibility.

## Verification Summary (this wave)
- TBD

## Constraints
- No reset, revert, stash, clean, commit, or push.
- All existing modifications and untracked files preserved.
- No real NVIDIA/API requests; no production database changes.
- Read-only audit only; no source code modifications.
