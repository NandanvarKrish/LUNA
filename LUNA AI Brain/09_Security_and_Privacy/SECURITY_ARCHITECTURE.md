# SECURITY ARCHITECTURE

> **Decision Status:** `CONFIRMED` (Permission-Aware, Local-First Privacy, Zero-Trust Principles) | `PROPOSED` (Risk Tiers & Enforcement Pipeline) | `UNDECIDED` (Default Approval Granularity, `OQ-17`, `OQ-18`)

---

## 1. Subsystem Overview

The **Security and Permission Engine** acts as the mandatory, deterministic **Policy Enforcement Point (PEP)** sitting between LUNA's cognitive/automation layers and every side-effecting subsystem (Computer Control, File Management, Browser/Internet, Package Management, Vision, Memory, and Plugins).

**Core Invariant:** An AI model can *propose* an action; it can **never** authorize or execute an action directly.

---

## 2. Zero-Trust Enforcement Pipeline

```mermaid
flowchart LR
    CALL["Tool Call Proposal\n(From AI / Automation / Plugin)"] --> PARSE["1. Deterministic Schema & Arg Sanitizer\n(Reject Shell Injection / Path Traversal)"]
    PARSE --> CLASS["2. Risk Tier Classifier\n(T0 Read | T1 Reversible Write | T2 Control/Net | T3 Destructive)"]
    CLASS --> LOCK["3. Privacy Locks Check\n(Offline Lock / Mic Mute / Incognito / App Blacklist)"]
    LOCK --> POL["4. Capability Grant Check\n(Path / Domain / App Scope)"]
    POL -->|Explicit Approval Required| PROMPT["5. Human-in-the-Loop Approval Gate\n(Visual Preview + Physical/Explicit Confirm)"]
    POL -->|Scoped Auto-Allow| EXEC["6. Sandboxed Execution Driver"]
    PROMPT -->|Approved| EXEC
    PROMPT -->|Denied / Timeout| LOG_DENY["Audit Log (DENIED)"]
    EXEC --> AUDIT["Audit Log (EXECUTED + Verification Result)"]
```

---

## 3. Four-Tier Risk Model (`PROPOSED`)

| Tier | Description | Examples | Default Policy (`PROPOSED`) |
|---|---|---|---|
| **T0 — Read-Only Local** | Non-mutating reads inside authorized scopes | Read system RAM, search indexed notes, read authorized PDF, media status | Auto-allowed within granted scopes |
| **T1 — Reversible Local Write** | Safe, undoable local state changes | Create note/task/reminder, move/rename file within workspace (with undo journal), Trash file | Single-item in active workspace may auto-allow or quick-confirm; batch moves require preview |
| **T2 — OS Control / Network / Apps** | Interacting with desktop UI, launching apps, online fetch/browse, workflow activation | Click UI element, change Dark Mode, web search, Playwright navigation, plugin call | Prompt on first use / session scope / explicit per-action preview |
| **T3 — Destructive / Privileged** | Hard-to-reverse or high-impact system changes | Permanent delete (`unlink`), package install/upgrade/uninstall, force-quit app, form submit/download, delete all memories | **Always require explicit user confirmation** (never auto-approved by AI) |

---

## 4. Protected Core Boundaries

- LUNA's own `permission_grants`, `audit_log`, and policy rules are **immutable to AI tools and plugins**—only direct user interaction in the Security Settings UI can modify permissions.
- All security checks are deterministic code—zero LLM judgment in allow/deny decisions.

---

## 5. Related Documentation

- [FEATURE_SECURITY_AND_PRIVACY.md](../02_Feature_Documentation/FEATURE_SECURITY_AND_PRIVACY.md) — Full 24-section feature specification.
- [PERMISSIONS_SANDBOXING_AND_AUDIT.md](./PERMISSIONS_SANDBOXING_AND_AUDIT.md) — Capability tokens, OS TCC, plugin isolation, and audit schema.
- [PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md](./PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md) — Threat model, prompt-injection defense, and data deletion.
- [TRANSPARENCY_CONFIRMATION_AND_FEEDBACK_UX.md](../13_UI_UX/TRANSPARENCY_CONFIRMATION_AND_FEEDBACK_UX.md) — How users preview and approve T1–T3 actions.
- [SYSTEM_ARCHITECTURE.md](./../10_System_Architecture/SYSTEM_ARCHITECTURE.md) — How Security gates every subsystem.
