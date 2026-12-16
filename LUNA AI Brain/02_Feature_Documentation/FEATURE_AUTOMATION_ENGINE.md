# Feature: Automation Engine

## 1. Overview
The **Automation Engine** enables users to turn natural-language requests or templates into repeatable, stateful multi-step workflows that run on demand, on schedules, or in response to local system/file events—with built-in monitoring, retries, cancellation, and human approval gates.

## 2. Purpose
To empower non-programmers and power users alike to automate recurring local workflows (file organization, daily summaries, backups, app routines) safely without writing brittle shell scripts or relying on cloud automation SaaS.

## 3. Problem Statement
Native OS tools (cron, LaunchAgents, Automator/Shortcuts, Task Scheduler) are fragmented, hard to debug, lack AI-assisted creation, and offer poor visibility into partial failures or approval checkpoints.

## 4. Goals
- Translate natural-language instructions into inspectable, deterministic workflow definitions (DAG / state machine).
- Support manual, scheduled, conditional, and event-triggered execution in the background.
- Persist execution history, logs, and checkpoints in local storage so tasks survive restarts cleanly.
- Require explicit user approval before workflows perform destructive, external, or high-risk steps.

## 5. Detailed Functionality
- **Natural-Language Automation Creation:** User describes a goal; LUNA drafts a structured workflow (triggers, conditions, steps, approval gates) for user review before enabling.
- **Multi-Step & Conditional Workflows:** Sequential, parallel-safe, and branching (`if/else`, `for-each` with item limits) workflow graphs combining File, AI, Control, Internet, and Productivity tools.
- **Scheduled Automation:** Cron expressions, interval timers, and one-shot delayed tasks (including missed-run policies when laptop was asleep).
- **Event-Triggered Automation:** Filesystem watchers (new file in `Downloads`), app lifecycle events, battery/power thresholds, or startup triggers.
- **Background Tasks & Task Monitoring:** Non-blocking execution queue with real-time progress, step status, and CPU/RAM throttling so background jobs don't degrade foreground voice/UI responsiveness.
- **Execution History:** Queryable run logs showing timestamps, inputs, step outputs, verification results, and errors.
- **Cancellation, Retry & Error Recovery:** Mid-run abort, configurable exponential backoff for transient failures (e.g., network timeout), and rollback/compensation hints where supported.
- **User Approval Requirements:** Workflows pause at `AwaitingApproval` checkpoints and notify the user before deleting files, sending external requests, or installing packages.
- **Automation Templates:** Built-in starter templates (e.g., *"Weekly Downloads Cleanup"*, *"Morning Briefing"*, *"PDF Receipt Extractor"*).

## 6. User Experience
- Workflows are presented visually as clean step-by-step cards (not opaque code) so users know *exactly* what will run before activating.
- Dedicated **Automations** view lists active schedules, paused approval prompts, and run history.

## 7. Voice Interaction
- *"Create an automation to summarize new PDFs added to my Research folder"* → drafts workflow and reads back summary for confirmation.
- *"Pause my morning cleanup automation"* or *"What automations ran today?"*

## 8. Text and Visual Interaction
- Visual workflow editor / inspector showing Trigger → Conditions → Steps → Approval Gates → Output.
- Interactive approval toast/modal showing exact affected files or commands.

## 9. Internal Working Mechanism
1. **Authoring:** LLM (`qwen3.5:9b` / `qwen2.5-coder:7b`) emits a typed JSON/YAML **Workflow Spec** validated against a strict schema (no arbitrary `eval()`).
2. **Registration:** Workflow persisted in SQLite (`automations` table); triggers registered with Scheduler / File Watcher.
3. **Trigger & Dispatch:** When triggered, Engine creates a `workflow_run` record, checks resource budget (defers heavy AI steps if foreground voice or RAM pressure is critical), and steps through nodes.
4. **Gate & Verify:** Each step executes via **LUNA Core** tool dispatcher + **Security Engine**; high-risk steps suspend into `WAITING_APPROVAL`; post-conditions are verified and logged.

## 10. Architecture
Implements the **Automation Engine** subsystem coordinating with **LUNA Core**, **Security and Permission Engine**, **Local Storage Infrastructure**, and **System Monitoring Engine**. See [AUTOMATION_ARCHITECTURE.md](../07_Automation_Engine/AUTOMATION_ARCHITECTURE.md) and [WORKFLOW_EXECUTION_AND_TRIGGERS.md](../07_Automation_Engine/WORKFLOW_EXECUTION_AND_TRIGGERS.md).

## 11. Required Components
- NL-to-Workflow Compiler & Schema Validator
- Persistent Workflow Registry & Scheduler (with sleep/wake catch-up)
- OS Event Watcher (filesystem, battery, app events)
- Stateful DAG/Step Execution Runner
- Approval Queue & Notification Bridge
- Run History & Audit Store

## 12. AI Models and Runtime
- `qwen3.5:9b` or `qwen2.5-coder:7b` for compiling natural language into validated workflow graphs.
- Deterministic workflows that do not require reasoning (e.g., file sorting by extension/date) execute with **zero LLM RAM** unless an AI step (like summarizing PDFs) is explicitly part of the workflow.

## 13. Technologies and Libraries
- Scheduler: `APScheduler` (Python) or Tokio/cron-rs (`Rust`) (`UNDECIDED`).
- Filesystem watch: `watchdog` (Python) or `notify` crate (Rust) (`UNDECIDED`).
- Persistence: SQLite workflow & run-state tables (`PROPOSED`).

## 14. Data Flow
`NL Prompt / Template` → `Schema-Validated Workflow Spec` → `User Activation` → `Trigger Event` → `Runner Queue` → `Security Check / Approval Gate` → `Tool Execution + Verification` → `Run History Log`.

## 15. Permissions
- Workflows inherit only the explicit **scoped permissions** granted at creation/activation time (e.g., read `~/Downloads`, write `~/Documents/Sorted`).
- Escalated or unapproved steps pause and request interactive confirmation; background jobs cannot silently expand scope.

## 16. Security and Privacy
- Prevents runaway loops (max iterations, max file count per run, rate limits).
- Sandboxes workflow expressions (no arbitrary Python/shell injection from filenames or file contents).
- Full audit log links every automated change to its `workflow_id` and `run_id`.

## 17. Dependencies
- Depends on: [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md), [AI Assistant and Intelligence](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md), [System Monitoring](./FEATURE_SYSTEM_MONITORING.md).
- Orchestrates: [File Utilities](./FEATURE_FILE_UTILITIES.md), [Computer Control](./FEATURE_COMPUTER_CONTROL.md), [Internet Tools](./FEATURE_INTERNET_TOOLS.md), [Productivity](./FEATURE_PRODUCTIVITY.md).

## 18. Error Handling
- Transient errors (locked file, temporary offline) → retry up to N times per policy.
- Permanent errors (missing folder, permission revoked) → mark run `FAILED`, preserve partial step state, alert user.
- App crash mid-run → recover incomplete runs on startup without duplicating irreversible steps (idempotency keys where possible).

## 19. Performance Requirements
- Idle scheduler overhead: < 0.5% CPU, < 20 MB RAM.
- Background AI steps automatically yield to interactive voice/user requests on 16 GB RAM.

## 20. Testing and Acceptance Criteria
- Deterministic state-machine tests for scheduling, missed-run catch-up, retries, cancellation, and crash recovery.
- Approval-gate tests verifying destructive steps never execute without user confirmation.

## 21. Limitations
- Background automations only run while LUNA's host service/app is active (unless optional OS background agent/LaunchAgent is later enabled by user).
- Sleep/lid-closed states pause scheduled execution until wake.

## 22. Future Scope
- Shareable signed workflow recipes; cross-device trigger sync (`FUTURE`).

## 23. Related Documentation
- [AUTOMATION_ARCHITECTURE.md](../07_Automation_Engine/AUTOMATION_ARCHITECTURE.md)
- [WORKFLOW_EXECUTION_AND_TRIGGERS.md](../07_Automation_Engine/WORKFLOW_EXECUTION_AND_TRIGGERS.md)
- [FEATURE_FILE_UTILITIES.md](./FEATURE_FILE_UTILITIES.md)
- [PERMISSIONS_SANDBOXING_AND_AUDIT.md](../09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md)

## 24. Decision Status
- Core automation engine capabilities & approval requirements: `PROPOSED`
- Workflow DSL format and scheduler library: `UNDECIDED`
