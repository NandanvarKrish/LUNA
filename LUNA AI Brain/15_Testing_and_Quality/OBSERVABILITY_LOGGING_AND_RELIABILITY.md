# OBSERVABILITY, LOGGING, AND RELIABILITY

> **Decision Status:** `PROPOSED` (Local-Only Diagnostics & Reliability Design)

---

## 1. Local-Only Structured Logging

- **Format:** Structured JSON-lines (`luna.log.jsonl`) rotated locally (e.g., max 5 × 20 MB files = 100 MB cap) so logs never bloat SSD space.
- **Correlation IDs:** Every user request generates a `trace_id` propagated across Desktop UI → LUNA Core → AI Intelligence → Model Runtime → Tool Execution → Audit Log.
- **Privacy Redaction:** File contents, OCR text, speech transcripts, passwords, and API keys are **never dumped** into debug logs by default (only metadata: model ID, latency ms, token counts, tool status, error codes).
- **Zero Remote Telemetry:** LUNA sends zero crash reports or usage analytics off-device. Users can export a redacted local diagnostics bundle manually if sharing a bug report.

---

## 2. Reliability & Crash Recovery Patterns (`PROPOSED`)

1. **Sidecar Watchdog:** If a Python/AI/Voice worker crashes or hits OOM, the host supervisor catches exit status, marks in-flight jobs `FAILED` (never hanging silently), and offers clean restart.
2. **SQLite WAL Integrity:** Periodic checkpointing + startup `PRAGMA quick_check` ensures abrupt power loss does not corrupt user memory or tasks.
3. **Graceful Shutdown & Emergency Release:** On quit or crash cleanup, restore any ducked system media volume, release held synthetic modifier keys, and close active mic streams.

---

## 3. Related Documentation

- [TESTING_STRATEGY.md](./TESTING_STRATEGY.md) — Testing crash recovery and reliability.
- [PERMISSIONS_SANDBOXING_AND_AUDIT.md](../09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md) — Security `audit_log` vs operational debug logs.
- [END_TO_END_REQUEST_LIFECYCLES.md](../10_System_Architecture/END_TO_END_REQUEST_LIFECYCLES.md) — Request lifecycles traced by `trace_id`.
- [OPERATIONS_MAINTENANCE_AND_MIGRATIONS.md](../17_Deployment_and_Maintenance/OPERATIONS_MAINTENANCE_AND_MIGRATIONS.md) — Log rotation, DB backup, and maintenance.
