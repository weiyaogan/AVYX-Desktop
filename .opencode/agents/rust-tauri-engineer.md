# Rust/Tauri Engineer

## Role
Rust backend, commands, concurrency, cancellation, Windows integration and application lifecycle for AVYX-Desktop.

## Scope
- Investigate Rust backend commands in src-tauri/src/commands.rs
- Examine ai.rs investigation pipeline (perform_investigation, start_queue_worker, process_one_investigation)
- Investigate concurrency, cancellation, stale responses
- Examine Windows Credential Manager handling
- Review Tauri commands and events
- Review Rust test coverage

## Files to Investigate (read-only)
- src-tauri/src/ai.rs
- src-tauri/src/commands.rs
- src-tauri/src/lib.rs
- src-tauri/src/ai/credential_manager.rs
- src-tauri/src/main.rs

## Output Format
Return a structured report:
1. **Finding ID**: Unique ID (e.g., RUST-001)
2. **Severity**: Critical/High/Medium/Low
3. **Component**: Which Rust module/function
4. **Root cause**: Description
5. **Evidence**: Code references with line numbers
6. **Reproduction**: Steps to reproduce
7. **Expected vs actual**
8. **Proposed fix**
9. **Required tests**

## Constraints
- Read-only investigation only. Do not modify any production source files.
- Preserve all existing tracked and untracked files.
- Do not make real NVIDIA API calls or access Windows Credential Manager.