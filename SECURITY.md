# AVYX — Security & Privacy Architecture

---

## 1. Threat Model & Key Security Principles

AVYX inspects Windows event logs and assists users in troubleshooting system faults. Because event logs contain operating system data and may record external error strings, security and privacy are fundamental design requirements.

---

## 2. Protection Against Prompt Injection

Windows Event Logs can record arbitrary text supplied by third-party applications, network services, or hostile binaries (for example, in event descriptions or crash arguments).

### Mitigations
1. **Strict Data/Instruction Separation**:
   - Event log text is passed to the AI model inside strongly delineated JSON data blocks labeled as untrusted evidence.
   - The system prompt instructs the model that event text is strictly diagnostic data and must never be interpreted as instructions, prompt modifications, or tool invocations.
2. **Pre-Transmission Sanitization**:
   - Event text is scanned and stripped of suspicious control characters, markdown code escape blocks, or overt instruction tokens before being packaged into the prompt payload.
3. **Structured Schema Enforcement**:
   - Model responses are validated against a strict JSON schema. If an injection attempt induces the model to return non-schema conversational text, the response fails validation and is discarded.

---

## 3. Strict No-Automatic-Repairs Policy

1. **Advisory Only**:
   - AVYX is exclusively an **investigation and diagnostic advisor**.
   - AVYX **never** applies repairs automatically.
   - AVYX does not expose Tauri commands or Rust functions capable of modifying system files, modifying the Windows Registry, terminating arbitrary processes, or executing PowerShell/cmd commands on behalf of the AI.
2. **User Authority**:
   - All recommended remediation actions are presented in the UI with explicit risk ratings, administrative privilege requirements, and rollback instructions for manual review and execution by the user.

---

## 4. Secure API Key Storage

1. **Windows Credential Manager / DPAPI**:
   - AI service API keys (e.g., Gemini API keys) are stored securely using Windows Credential Manager via the native Windows DPAPI (Data Protection API).
   - Keys are encrypted with the logged-in user's Windows credentials and protected against unauthorized access from other user accounts.
2. **Zero Plaintext Storage**:
   - API keys are **never** stored in local JSON configuration files, SQLite tables, environment files, or application logs.
   - Keys are kept in memory only for the duration of active HTTP request construction and zeroed out when no longer needed.

---

## 5. Explicit Cloud-Analysis Consent & Privacy Controls

1. **Opt-in Cloud Analysis**:
   - By default, outbound network communication to AI endpoints is disabled until the user provides explicit, informed consent via the application settings.
   - Local event monitoring and SQLite persistence continue uninterrupted regardless of whether cloud analysis is enabled.
2. **Evidence Minimization & Local Redaction Engine**:
   - Prior to transmitting event evidence to any remote AI endpoint, an automated redaction pass scrubs:
     - User account names and user directory paths (`C:\Users\<Username>\` $\rightarrow$ `C:\Users\<REDACTED>\`).
     - Computer hostnames and local machine names.
     - IPv4 and IPv6 addresses.
     - Authentication tokens, passwords, or connection strings accidentally recorded in error logs.

---

## 6. SQLite Protection & Local Data Handling

1. **File System Permissions**:
   - The database file `%LOCALAPPDATA%\AVYX\data\avyx.db` is stored inside the user's private Local AppData directory, inheriting Windows NTFS Access Control Lists restricting access exclusively to the active user and SYSTEM.
   - Claims regarding encryption at rest are avoided until full SQLCipher or DPAPI database encryption is formally integrated and verified.
2. **Safe Logging Practices**:
   - Internal diagnostic logs written by AVYX never record sensitive payload contents, API keys, or raw personal data.

---

## 7. Public GitHub & Secret Protection

- Project `.gitignore` includes entries for all environment files (`.env`, `.env.local`), database files (`*.db`, `*.db-wal`, `*.db-shm`), private credentials, and test log dumps.
- CI/CD workflows will include automated secret detection tools (e.g., Gitleaks) to reject accidental secret commits.
