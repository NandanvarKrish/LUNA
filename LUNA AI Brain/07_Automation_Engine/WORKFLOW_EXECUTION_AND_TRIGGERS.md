# WORKFLOW EXECUTION AND TRIGGERS

> **Decision Status:** `PROPOSED` (Trigger & Execution Mechanics) | `UNDECIDED` (Exact Scheduler/Watcher Implementation)

---

## 1. Trigger Types

| Trigger Kind | Mechanism | Debounce / Safety Policy | Example |
|---|---|---|---|
| **Manual / Voice / Shortcut** | Immediate enqueue | Standard user session permissions | *"Run my Weekly Cleanup workflow"* |
| **Cron / Calendar Schedule** | Time-based schedule (`cron` expr or interval) | Configurable missed-run policy (`skip`, `run_once_on_wake`, `prompt`) | Every Friday at 18:00 |
| **One-Shot Timer / Reminder** | Exact timestamp wake | Persists across app restarts in SQLite | Remind in 45 minutes |
| **Filesystem Watcher** | OS FSEvents / ReadDirectoryChanges / inotify | 500–2000 ms debounce + ignore `.tmp`/`.crdownload`/`.part` incomplete downloads | New `.pdf` added to `~/Downloads` |
| **System / App Event** | Battery threshold, app launch/exit, idle timer | Cooldown window to prevent trigger storms | Game launched → trigger Game Mode |

---

## 2. Conditional Branching & Loops

Workflow specs support deterministic predicates without arbitrary scripting:
- **Conditionals:** `equals`, `contains`, `regex_match`, `file_size_gt`, `extension_in`, `is_online`, `ram_free_gt`.
- **Bounded Iteration:** `for_each` loops enforce a hard `max_iterations` cap (default e.g. 200 items) and batch approval previews so a rogue wildcard never affects thousands of files unexpectedly.

---

## 3. Run Lifecycle States

`QUEUED` → `RUNNING` → (`WAITING_APPROVAL` ↔ `RUNNING`) → `VERIFYING` → (`SUCCEEDED` | `PARTIAL_FAILURE` | `FAILED` | `CANCELLED`).

- **Retries:** Transient errors (e.g., file briefly locked by browser download or offline blip) retry with exponential backoff (`5s`, `20s`, `60s`) up to `max_retries`.
- **Cancellation:** User can cancel at any moment via UI or voice; runner halts before the next step and records `CANCELLED` with exact last completed step.

---

## 4. Related Documentation

- [AUTOMATION_ARCHITECTURE.md](./AUTOMATION_ARCHITECTURE.md) — High-level Automation Engine design.
- [FEATURE_AUTOMATION_ENGINE.md](../02_Feature_Documentation/FEATURE_AUTOMATION_ENGINE.md) — Feature specification.
- [FEATURE_PRODUCTIVITY.md](../02_Feature_Documentation/FEATURE_PRODUCTIVITY.md) — Reminders & daily briefing triggers.
- [TRANSPARENCY_CONFIRMATION_AND_FEEDBACK_UX.md](../13_UI_UX/TRANSPARENCY_CONFIRMATION_AND_FEEDBACK_UX.md) — Approval notifications & run history UI.
