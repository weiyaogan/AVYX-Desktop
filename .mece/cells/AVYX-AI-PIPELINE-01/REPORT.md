# AVYX — AI Investigation Pipeline Reliability — CELL REPORT

## Status: DONE

## Goal
Fixed three remaining defects in the AVYX AI investigation pipeline:
1. `pending_key` entries not requeued when an API key is saved
2. `in_progress` entries not recovered after worker crash/restart
3. Frontend status stuck on "Queued for Analysis" indefinitely

## NVIDIA Integration Preserved
- Endpoint: `https://integrate.api.nvidia.com/v1/chat/completions` (unchanged)
- Auth: `Authorization: Bearer {api_key}` (unchanged, value never logged/leaked)
- Models: `nvidia/nemotron-3.5-lightning-30b-a3b` with fallback `nvidia/nemotron-3-ultra-550b-a55b`
- Request/response: OpenAI-compatible NVIDIA NIM structure

## Files Changed
- `src-tauri/src/db.rs` — Schema migration version 4: add `claimed_by` and `claimed_at` TEXT columns to `investigation_queue` for worker lease tracking (backward-compatible, idempotent)
- `src-tauri/src/ai.rs`: 
  - `start_queue_worker`: generates unique `worker_id`; startup recovery reclaims stale `in_progress` entries (claim older than 10 min or different worker); if report exists → reconcile to completed; else → requeue to pending; claims jobs with worker lease before processing
  - `finalize_investigation_result`: clears `claimed_by`/`claimed_at` on all terminal transitions (completed/cancelled/failed)
- `src-tauri/src/commands.rs`: `set_nvidia_api_key` now takes `app_handle`; after saving key, requeues `pending_key` → `pending`, clears `last_error`, updates timestamp, emits `avyx://investigation_enqueued`
- `src/App.tsx`: added non-terminal polling fallback (5s interval while pending/in_progress/pending_key); sequence guard on report fetches; timer cleanup on unmount/selection change
- `src-tauri/src/ai.rs` tests: new tests 15-19 (NVIDIA request path/Bearer auth/payload/parsing, no key leak, in_progress recovery, reconcile-to-completed, finalize clears lease)
- `src-tauri/src/commands.rs` tests: pending_key requeue when key saved

## Verification
- `cargo test` (full Rust suite): **63 passed, 0 failed**
- `cargo test` (frontend vitest): **29 passed, 0 failed**
- `cargo check`: clean — 0 errors (6 pre-existing warnings)
- `cargo fmt --check`: clean — no diffs
- Frontend `vite build`: clean — no errors/warnings
- `cargo build --release`: finished successfully — `avyx.exe` (13,463,552 bytes, 12/8/2026 3:02:01 PM)
- Windows launch smoke test: **PASSED** — `avyx.exe` launched (PID 20732), window responsive after 8s, no crashes/errors/blank screens, closed cleanly

## New Test Coverage (acceptance criteria)
1. Pending investigation picked up automatically → covered by worker lease logic + existing tests
2. Missing API key → recoverable `pending_key` state → `test_pending_key_requeued_when_api_key_saved`
3. Saving key restarts investigation → `set_nvidia_api_key` requeues pending_key + emits event
4. Crashed worker's abandoned job safely recovered → `test_in_progress_recovery_after_crash`, `test_in_progress_recovery_reconciles_to_completed_when_report_exists`
5. Successful mocked inference → report + completed queue → `test_call_nvidia_api_request_path` + existing tests
6. Failed inference → useful error, not stuck queued → `test_call_nvidia_api_http_error_no_key_leak` + existing tests
7. Frontend reflects correct status → polling fallback + sequence guard in App.tsx
8. Cancellation + terminal-state protections still work → existing MECE tests 13-14 + finalize lease clearing

## Constraints Observed
- No dependencies installed or updated
- No source files modified merely to make tests pass
- No package manifests or lockfiles altered (package.json/package.json unchanged beyond pre-existing)
- No database contents, credentials, settings, or user data changed
- No reinstall, reset, revert, stash, clean, commit, or push
- Windows compatibility maintained
- No real API keys or real NVIDIA requests during testing (mock servers used)
- NVIDIA provider integration NOT replaced with Gemini

## Remaining Risks
- Concurrent finalization from multiple workers not tested (conditional WHERE clauses provide DB-level protection)
- `test_nvidia_api_key` makes a real network call when invoked (only on explicit user click; not triggered automatically)
