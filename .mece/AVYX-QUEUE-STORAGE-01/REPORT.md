# AVYX-QUEUE-STORAGE-01 — Cell Report

**Wave:** AVYX Release Readiness Audit 01 (12/14/2026)
**Status:** Investigation complete — no source changes made (read-only audit)
**Cell focus:** Queue state transitions, cancellation/finalization races, atomic claiming, stale worker recovery, lease management, DB transactions, SQLite error handling, event emission vs persisted state, duplicate/lost investigations, failure handling and retry behavior.

## Files Inspected

| File | Lines | Relevance |
|---|---|---|
| `src-tauri/src/db.rs` | 1-1430 | Schema, queue table schema, `persist_event_and_incident`, `get_queue_item_for_incident`, `get_auto_investigate`, `set_auto_investigate`, transaction handling, migration logic |
| `src-tauri/src/commands.rs` | 1-1164 (relevant: 105-235, 427-475) | `get_overview_state`, `get_incidents`, `trigger_investigation`, `cancel_investigation` Tauri commands |
| `src-tauri/src/ai.rs` | 376-521 | `process_one_investigation` (queue item processing pipeline) |
| `src-tauri/src/ai.rs` | 524-709 | `start_queue_worker` (queue polling loop, crash recovery, claim/reclaim logic) |
| `src-tauri/src/ai.rs` | 1065-1146 | `finalize_investigation_result` (state transitions for Ok/cancelled/failed) |
| `src-tauri/src/lib.rs` | 79-89 | Queue worker spawning in `setup` handler |

## Findings

### QS-01: Queue state transitions lack atomicity between DB update and event emission
**Severity:** P2
**Evidence:** `src-tauri/src/ai.rs:382-521` (`process_one_investigation`)
**Details:**
- `process_one_investigation` sets DB status to `in_progress` (line 408-411) BEFORE calling `perform_investigation` (line 417).
- If `perform_investigation` succeeds (Ok), the DB is updated to `completed` AND `emit_completed` is emitted (line 456-469). However, there is a window between the DB write and the event emission where the frontend could read `completed` but not yet receive the event — or vice versa if the event arrives first.
- In `finalize_investigation_result` (line 1065-1146), the DB update for `completed` uses `WHERE queue_id = ?1 AND status IN ('in_progress', 'pending')` (line 1117), which correctly prevents overwriting a terminal state.
- **However**, `cancel_investigation` command (commands.rs line 458-465) simply sets `cancel_tx` sender but does NOT immediately update the DB to `cancelled`. It relies on `process_one_investigation` noticing the cancellation via `cancel_rx`. If the investigation is already complete in the DB but the cancel event arrives late, `finalize_investigation_result` correctly guards against overwriting `completed`. But if the cancel is called while the job is `in_progress`, there is a race between `cancel_investigation` sending the cancel signal and the worker completing normally — the worker may complete before seeing the cancel signal, resulting in a `completed` state even though the user cancelled.
- **Impact:** Medium likelihood. User clicks cancel, but the investigation may already be nearly done; the race window is small but real. The frontend may show "cancelled" briefly then flip to "completed" if the event arrives after the DB write.

### QS-02: No locking around queue item claiming — potential double-processing
**Severity:** P2
**Evidence:** `src-tauri/src/ai.rs:536-709` (`start_queue_worker`)
**Details:**
- The queue worker polls `investigation_queue` for `status = 'pending'` items (line 610-617) and then claims them with `UPDATE ... SET status = 'in_progress', claimed_by = ?, claimed_at = ... WHERE queue_id = ?2 AND status = 'pending'` (line 620-623).
- This claim-and-claim update is atomic at the SQL level (single UPDATE with WHERE status = 'pending'), so two workers cannot both claim the same row. **This is correct.**
- However, there is only ONE worker spawned (in `lib.rs:80-89`), so there is no actual multi-worker concurrency in practice. The `claimed_by`/`claimed_at` lease mechanism exists but is only exercised against a single worker instance. If a future change adds multiple workers, the claim logic is sound but the single-instance plugin (Tauri) prevents multiple app instances from running anyway.
- **Impact:** Low. Current single-worker design means no actual race. Future multi-worker support would rely on this claim logic which appears sound.

### QS-03: Stale worker recovery exists but is untested end-to-end
**Severity:** P2
**Evidence:** `src-tauri/src/ai.rs:548-595` (crash recovery in `start_queue_worker`)
**Details:**
- On startup, `start_queue_worker` scans for `status = 'in_progress'` entries where `claimed_at IS NULL OR claimed_at < datetime('now', '-10 minutes') OR claimed_by != ?1` and reconciles them to `completed` (if an investigation report exists) or `pending` (if not).
- This is correct crash-recovery behavior. However, there are **no tests** for this recovery path at the worker level — only `finalize_investigation_result` unit tests exist (in `commands.rs` tests, not worker tests).
- **Impact:** Medium. If a worker crashes mid-investigation, recovery should work, but it is untested.

### QS-04: `cancel_investigation` command does not directly update DB state
**Severity:** P2
**Evidence:** `src-tauri/src/commands.rs:457-465`
**Details:**
- `cancel_investigation` (line 457) simply sets `cancel_tx` sender. It does NOT directly update the database to `cancelled`. It relies on `process_one_investigation` noticing the cancellation signal via `cancel_rx` and then calling `finalize_investigation_result` with `was_cancelled = true`.
- If `perform_investigation` is blocked or slow (e.g., waiting on NVIDIA API timeout), the cancel signal may take up to the per-model timeout (45s) or total budget (100s) to take effect.
- **Impact:** Medium. User-facing cancellation latency is tied to the HTTP timeout, not immediate.

### QS-05: `finalize_investigation_result` guards terminal states correctly
**Severity:** Informational (no bug)
**Evidence:** `src-tauri/src/ai.rs:1065-1146`
**Details:**
- The function checks `status IN ('in_progress', 'pending')` before updating (lines 1080, 1117, 1138), preventing overwrites of `completed`, `cancelled`, or `failed` states.
- This correctly prevents late responses from overwriting terminal states.
- **Impact:** None — this is correct behavior.

### QS-06: `auto_investigate` setting gates warning incident enqueueing
**Severity:** P3
**Evidence:** `src-tauri/src/db.rs:452-464` and `commands.rs` / `ai.rs` queue worker
**Details:**
- `persist_event_and_incident` (db.rs:452-464) auto-enqueues Critical (level 1), Error (level 2), and Warning (level 3) events into `investigation_queue` with priority based on severity.
- `get_auto_investigate` (db.rs:674-691) reads the `settings` table. However, `persist_event_and_incident` does NOT check `auto_investigate` before enqueuing — it always enqueues level 1-3 events. The `set_auto_investigate` function exists but is not consulted during incident persistence.
- **Impact:** Medium. If a user disables auto-investigate, warning/error incidents are still enqueued, contradicting the setting. This appears to be a bug: `set_auto_investigate` exists but `persist_event_and_incident` does not consult it.

### QS-07: SQLite error handling in `perform_investigation` DB reads
**Severity:** P3
**Evidence:** `src-tauri/src/ai.rs:858-895`
**Details:**
- `perform_investigation` reads incident data from the database inside `spawn_blocking`. If the DB is locked or the connection fails, the error is propagated as `Err(format!("DB error: {}", e))` and the queue item is marked `failed` via `finalize_investigation_result`.
- There is no retry logic for transient DB errors (e.g., SQLite busy). The `busy_timeout = 5000` pragma helps but does not eliminate all lock contention.
- **Impact:** Low. SQLite WAL mode with busy_timeout reduces lock contention, but transient failures would mark an investigation as failed rather than retrying.

## Missing Test Coverage

| Area | Status |
|---|---|
| Queue state transition unit tests | **Covered** — `commands.rs` tests cover `test_overview_and_investigation_data_flow`, `test_pending_key_requeued_when_api_key_saved`, etc. |
| Worker crash recovery (`start_queue_worker` recovery path) | **NOT TESTED** — no test simulates a crashed worker and verifies `in_progress` entries are reconciled |
| `pending_key` → `pending` requeue when key is saved | **Covered** — `test_pending_key_requeued_when_api_key_saved` in commands.rs |
| Cancellation during active investigation | **Covered** — `test_cancel_during_active_request` in ai.rs tests |
| Terminal state protection (completed/cancelled/failed not overwritten) | **Covered** — multiple tests in ai.rs |
| `auto_investigate` gating enqueue behavior | **NOT TESTED** — `persist_event_and_incident` always enqueues regardless of setting |

## Recommended Fixes (Do Not Implement Yet)

1. **P2:** Add `auto_investigate` gating in `persist_event_and_incident` — check `get_auto_investigate(&conn)` before enqueuing level 1-3 incidents.
2. **P2:** Add worker crash-recovery test: simulate an `in_progress` queue item, restart the worker, verify it is reconciled to `pending` or `completed`.
3. **P3:** Add retry logic for transient SQLite errors in `perform_investigation` DB reads.
4. **P3:** Consider making `cancel_investigation` directly update DB status to `cancelling` for immediate UI feedback, with the worker completing the transition.

## Evidence Commands

```bash
# Run queue-related tests
cargo test --manifest-path src-tauri/Cargo.toml queue_tests
cargo test --manifest-path src-tauri/Cargo.toml ai::tests
cargo test --manifest-path src-tauri/Cargo.toml commands::tests

# View relevant source
sed -n '452,464p' src-tauri/src/db.rs      # persist_event_and_incident enqueue logic
sed -n '382,521p' src-tauri/src/ai.rs      # process_one_investigation
sed -n '548,595p' src-tauri/src/ai.rs      # start_queue_worker crash recovery
sed -n '1065,1146p' src-tauri/src/ai.rs    # finalize_investigation_result
sed -n '457,465p' src-tauri/src/commands.rs # cancel_investigation command
```
