# AUTOMATION ARCHITECTURE

> **Decision Status:** `PROPOSED` (Declarative Workflow Graph & Runner Design) | `UNDECIDED` (Scheduler & Watcher Libraries)

---

## 1. Subsystem Overview

The **Automation Engine** compiles natural-language user requests or reusable templates into deterministic, schema-validated workflow graphs, executes them in the background in response to schedules or OS events, enforces approval gates before high-risk steps, and persists full audit and execution state locally.

---

## 2. Declarative Workflow Model (`PROPOSED`)

Rather than generating arbitrary unreviewed Python/bash scripts that execute blindly, LUNA represents workflows as **typed declarative DAGs / step graphs** stored in SQLite:

```mermaid
flowchart TD
    NL["Natural Language Request / Template"] --> COMP["AI Workflow Compiler\n(qwen3.5:9b / qwen2.5-coder:7b)"]
    COMP --> VAL["Schema Validator\n(Allowed Tools, Limits, Scoped Paths)"]
    VAL --> REV["User Visual Preview & Explicit Activation"]
    REV --> REG["Workflow Registry (SQLite)"]
    REG --> TRIG["Trigger Manager\n(Cron / Interval / File Watch / App / Manual)"]
    TRIG --> RUN["Workflow Runner\n(Resource-Aware Queue)"]
    RUN --> SEC["Security Policy & Approval Gate"]
    SEC -->|Pause for Consent| UI["User Approval Notification"]
    UI -->|Approved| EXEC["LUNA Core Tool Execution + Verification"]
    SEC -->|Pre-Authorized Safe Step| EXEC
    EXEC --> HIST["Run History & Recovery Checkpoint"]
```

---

## 3. Core Architectural Guarantees

1. **No Arbitrary Code Execution by Default:** Steps reference typed LUNA tools (`fs.list`, `fs.move`, `doc.summarize`, `productivity.notify`) rather than unconstrained `eval` or shell strings.
2. **Scoped Authority at Activation:** When a user activates a workflow, its permitted directories, domains, and max item bounds (e.g., `max_files_per_run = 100`) are frozen in the workflow's capability grant.
3. **Interactive Priority Yielding:** Background automation AI steps automatically pause or yield when the user initiates foreground voice/chat interaction or when `System Monitoring` signals memory pressure on 16 GB RAM.
4. **Crash Recovery:** Step checkpoints are committed after each step so interrupted runs do not silently lose state or repeat non-idempotent side effects.

---

## 4. Related Documentation

- [FEATURE_AUTOMATION_ENGINE.md](../02_Feature_Documentation/FEATURE_AUTOMATION_ENGINE.md) — Full 24-section feature specification.
- [WORKFLOW_EXECUTION_AND_TRIGGERS.md](./WORKFLOW_EXECUTION_AND_TRIGGERS.md) — Scheduling, file watchers, retries, and approval queues.
- [FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md](./FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md) — Safe file & document tools invoked by workflows.
- [PERMISSIONS_SANDBOXING_AND_AUDIT.md](../09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md) — Scoped tokens and audit records.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — Background throttling on 16 GB RAM.
