# AVYX-AI-PIPELINE-01 — Fix the Real Investigation Pipeline

## Goal
Fix three remaining defects in the AVYX AI investigation pipeline:
1. `pending_key` entries are not requeued when an API key is saved
2. `in_progress` entries are not recovered after a worker crash/restart
3. Frontend status can remain stale on "Queued for Analysis" indefinitely

## Constraints
- Preserve the recovered NVIDIA NIM integration (https://integrate.api.nvidia.com/v1/chat/completions, Bearer auth, Nemotron models, OpenAI-compatible request/response)
- Do NOT replace with Gemini or rewrite the provider integration
- Do not reset completed, failed, or cancelled entries indiscriminately
- Windows compatibility required
- No reset, revert, stash, clean, commit, or push
- Preserve all existing modifications, debug scripts, untracked files, credentials, database contents, user data
- No real API keys or real NVIDIA requests during testing

## Changes Required
1. **db.rs**: Schema migration version 4 — add `claimed_by` and `claimed_at` columns to `investigation_queue` for worker lease tracking
2. **ai.rs**: 
   - Worker startup recovery: reclaim stale `in_progress` entries using lease mechanism
   - If investigation report exists → reconcile queue to completed; else → requeue to pending
   - Worker claims jobs with worker_id + timestamp before processing
   - `finalize_investigation_result` clears lease columns on terminal state
3. **commands.rs**: `set_nvidia_api_key` requeues `pending_key` → `pending`, clears error, updates timestamp, emits event
4. **App.tsx**: Add polling fallback while status is pending/in_progress/pending_key; clean up timers; protect against stale async report overwriting
5. **SettingsPage.tsx**: Ensure "Test API Key" wording/behavior is truthful (real connection test only on explicit button click)

## Acceptance Criteria (tests)
1. Pending investigation picked up automatically
2. Missing API key → recoverable `pending_key` state
3. Saving key restarts the investigation
4. Crashed worker's abandoned job safely recovered
5. Successful mocked inference → report + completed queue
6. Failed inference → useful error, not stuck queued
7. Frontend reflects correct status
8. Cancellation + terminal-state protections still work

## Verification
- `cargo test` (full Rust suite)
- `cargo test` (frontend vitest)
- `cargo check`
- `cargo fmt --check`
- `cargo build --release`
- `npm run build` (frontend production build)
