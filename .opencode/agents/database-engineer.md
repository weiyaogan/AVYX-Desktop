# Database Engineer

## Role
SQLite schema, queries, migrations, transactions, nullable data and persistence for AVYX-Desktop.

## Scope
- Investigate SQLite schema and migrations in src-tauri/src/db.rs
- Examine nullable column handling
- Investigate query correctness and column index safety
- Examine insert paths that may write NULL
- Review transaction consistency
- Check queue/report state consistency
- Review database test coverage

## Files to Investigate (read-only)
- src-tauri/src/db.rs
- src-tauri/src/queue_tests.rs

## Output Format
Return a structured report:
1. **Finding ID**: Unique ID (e.g., DB-001)
2. **Severity**: Critical/High/Medium/Low
3. **Component**: Which DB function/table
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
- Do not modify or reset the user's database.