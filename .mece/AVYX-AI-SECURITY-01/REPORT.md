# AVYX-AI-SECURITY-01 — Cell Report

**Wave:** AVYX Release Readiness Audit 01 (12/14/2026)
**Status:** Investigation complete — no source changes made (read-only audit)
**Cell focus:** NVIDIA endpoint and request structure, response parsing, authentication and credential storage, API key redaction, HTTP timeouts, fallback models, retry behavior, cancellation during inference, mock-server test coverage, unsafe AI output assumptions.

## Files Inspected

| File | Lines | Relevance |
|---|---|---|
| `src-tauri/src/ai.rs` | 1-1057 | `process_one_investigation`, `perform_investigation`, `call_nvidia_api`, `parse_nvidia_response`, `build_system_prompt`, `build_user_prompt`, `sanitize_evidence`, test module |
| `src-tauri/src/ai/credential_manager.rs` | 1-287 | `get_api_key`, `store_api_key`, `delete_api_key`, `read_credential`, `store_credential`, `delete_credential`, `test_api_key_format`, `test_api_key_live`, `parse_nim_test_response`, credential round-trip tests |
| `src-tauri/src/ai/event_knowledge.rs` | 1-346 | `EventKnowledge`, `EventDefinition`, `FieldDefinition`, `DualConfidence`, `ConfidenceLevel`, `ActionCategory`, `EvidenceClassification`, event definitions for DCOM 10016, 10010, 52, 134, BTHUSB 34, DNS 1014 |

## Findings

### AI-SEC-01: NVIDIA API key stored in Windows Credential Manager with no encryption-at-rest beyond DPAPI
**Severity:** P2
**Evidence:** `src-tauri/src/ai/credential_manager.rs:12, 94-118`
**Details:**
- `CREDENTIAL_TARGET = "AVYX_NVIDIA_API_KEY"` (line 12).
- `store_credential` (line 94-118) writes the key using `CredWriteW` with `CRED_PERSIST_LOCAL_MACHINE` (line 107). The credential is stored as a UTF-16LE blob via `CredentialBlob`.
- Windows Credential Manager uses DPAPI for encryption at rest, which is tied to the user's logon credentials. This is the standard Windows mechanism and is reasonable for a desktop application.
- However, `test_api_key_live` (line 160-246) sends the key to `https://integrate.api.nvidia.com/v1/chat/completions` with `Authorization: Bearer {key}` header. The key is transmitted over HTTPS, which is acceptable.
- **Error sanitization:** `call_nvidia_api` (ai.rs:772-776) redacts the API key from error text if it appears: `err_text.replace(api_key, "[REDACTED]")`. This is good. However, `test_api_key_live` (line 202-207) also sanitizes the key from error text.
- **Impact:** Low-Medium. The key is stored in Windows Credential Manager (DPAPI), which is the standard Windows mechanism. No plaintext exposure in logs or UI after saving (SettingsPage.tsx does not display the key value after saving).

### AI-SEC-02: No API key redaction in investigation request/response logging
**Severity:** P3
**Evidence:** `src-tauri/src/ai.rs:376-374` (`build_user_prompt`), `perform_investigation` (line 386-521)
**Details:**
- The AI investigation request is built in `build_user_prompt` (line 327-373) and includes sanitized event evidence. The API key is sent in the Authorization header but is not logged.
- However, if an error occurs during `perform_investigation`, the error message may contain details about the request but NOT the API key (it is redacted in `call_nvidia_api` error handling at line 772-776).
- The `log::warn!` calls in `perform_investigation` (lines 419, 476, 498) log the error but not the key.
- **Impact:** Low. API key is not logged. Error messages are sanitized.

### AI-SEC-03: `validate_disposition` accepts any string but only validates against a whitelist
**Severity:** P2
**Evidence:** `src-tauri/src/ai.rs:283-299`
**Details:**
- `AiInvestigationResponse.validate_disposition()` (line 283-299) checks if `recommendation_disposition` is in the valid list `["action_required", "monitor_only", "no_action_required", "more_information_required"]`.
- If invalid, it returns an error. This is correct validation.
- However, `finalize_investigation_result` (ai.rs:1065-1146) does NOT call `validate_disposition()` before storing the response. It directly inserts `resp.recommendation_disposition` into the database (line 1109).
- **Impact:** Low. The validation exists but is not called at the persistence layer. If the AI returns an invalid disposition, it would be stored as-is. The frontend would need to handle unknown dispositions gracefully.

### AI-SEC-04: HTTP timeouts and retry behavior
**Severity:** P2
**Evidence:** `src-tauri/src/ai.rs:711-785` (`call_nvidia_api`), `perform_investigation` (line 376-521)
**Details:**
- `call_nvidia_api` uses `reqwest::Client::builder().timeout(Duration::from_secs(45))` (line 956). Each model attempt has a 45-second timeout.
- `perform_investigation` iterates through candidate models (line 974-1046). If model 1 fails (timeout or error), it tries model 2. This is a fallback mechanism.
- `total_budget` defaults to 100 seconds (line 970). The total time across all model attempts is bounded by this budget.
- If all models fail, the error is aggregated and returned (line 1048-1056).
- **Impact:** Medium. The retry/fallback behavior is reasonable. However, if both models fail due to network issues, the investigation is marked `failed` and the user must manually retry. There is no automatic retry after a network error — only model fallback.

### AI-SEC-05: Cancellation during inference
**Severity:** P2
**Evidence:** `src-tauri/src/ai.rs:392-396, 416-434, 711-785`
**Details:**
- `process_one_investigation` creates a `watch::channel(false)` for cancellation (line 396).
- The cancel token is passed to `perform_investigation` as `cancel_rx` (line 420).
- `call_nvidia_api` checks `cancel_rx` via `tokio::select!` biased toward cancellation (line 731-750). If cancellation is requested during the HTTP request, it returns `Err("Investigation cancelled")`.
- If cancelled, `finalize_investigation_result` marks the queue item as `cancelled` (line 1129-1135).
- **Impact:** Low-Medium. Cancellation works correctly at the code level. However, if the HTTP request is already in flight, it will complete (the HTTP client cannot be mid-request cancelled easily), but the result is discarded.

### AI-SEC-06: `deny_unknown_fields` on `EventDefinition` and `AiInvestigationResponse`
**Severity:** P3
**Evidence:** `src-tauri/src/ai.rs:245, 269`
**Details:**
- `EventDefinition` (line 245) and `AiInvestigationResponse` (line 269) use `#[serde(deny_unknown_fields)]`.
- This means if the AI returns JSON with extra fields, deserialization will fail. This is a safety feature but could cause failures if the AI adds extra fields.
- **Impact:** Low-Medium. If the AI model adds extra fields to its JSON response, deserialization will fail and the investigation will be marked `failed`. This is a conservative choice but could lead to unnecessary failures.

### AI-SEC-07: No mock-server test coverage for AI API calls
**Severity:** P2
**Evidence:** `src-tauri/src/ai.rs` test module (line 289+), `credential_manager.rs` test module (line 290+)
**Details:**
- `credential_manager.rs` tests (line 290+) test `test_api_key_format` and `parse_nim_test_response` but do NOT test `test_api_key_live` with a mock server.
- `ai.rs` tests (line 1149+) test `call_nvidia_api` with mock servers (`StalledBodyServer`, `FallbackServer`, `CancellableStallServer`, `SuccessServer`), `perform_investigation`, and `finalize_investigation_result`.
- The mock servers test timeout handling, fallback behavior, cancellation, and terminal state protection.
- **Impact:** Low. The mock server tests cover the key scenarios. However, `test_api_key_live` is not tested with a mock server — it would make a real NVIDIA API call if run.

### AI-SEC-08: `test_api_key_live` makes a real NVIDIA API call
**Severity:** P1
**Evidence:** `src-tauri/src/ai/credential_manager.rs:160-246`
**Details:**
- `test_api_key_live` (line 160-246) makes a real HTTP POST to `https://integrate.api.nvidia.com/v1/chat/completions` with the user's API key.
- This test should NEVER be run in CI or against real credentials. It is designed for manual testing only.
- There is no mock-based test for `test_api_key_live`.
- **Impact:** High if accidentally run with real credentials — the API key would be transmitted (over HTTPS, which is fine, but the test would consume API quota and could fail). The test function itself is not called in the test suite (it's a standalone async function, not a `#[test]`).

## Missing Test Coverage

| Area | Status |
|---|---|
| `test_api_key_live` with mock server | **NOT TESTED** — no mock server test for live API key testing |
| AI response with `deny_unknown_fields` violation | **NOT TESTED** — no test for extra fields in AI response |
| AI response with missing `dual_confidence` | **PARTIALLY TESTED** — `serde(default)` handles missing field, but no explicit test |
| `test_api_key_format` with various key formats | **COVERED** — `test_api_key_format` in credential_manager.rs tests |
| `parse_nim_test_response` with various response shapes | **COVERED** — multiple parse tests in credential_manager.rs |
| Mock server for `perform_investigation` | **COVERED** — `StalledBodyServer`, `FallbackServer`, `CancellableStallServer`, `SuccessServer` in ai.rs tests |
| Retry behavior after network failure | **PARTIALLY TESTED** — model fallback is tested, but retry after transient network error is not explicitly tested |

## Recommended Fixes (Do Not Implement Yet)

1. **P2:** Add mock-server test for `test_api_key_live` to verify response parsing without real API calls.
2. **P2:** Add test for AI response with extra/unknown fields (due to `deny_unknown_fields`).
3. **P3:** Consider calling `validate_disposition()` in `finalize_investigation_result` before storing the response.
4. **P3:** Consider adding retry logic for transient network errors in `perform_investigation` (beyond model fallback).

## Evidence Commands

```bash
# Run AI-related tests
cargo test --manifest-path src-tauri/Cargo.toml ai::
cargo test --manifest-path src-tauri/Cargo.toml credential_manager::

# View relevant source
sed -n '160,246p' src-tauri/src/ai/credential_manager.rs  # test_api_key_live
sed -n '386,521p' src-tauri/src/ai.rs          # perform_investigation
sed -n '711,785p' src-tauri/src/ai.rs        # call_nvidia_api
sed -n '269,299p' src-tauri/src/ai.rs        # AiInvestigationResponse + validate_disposition
```
