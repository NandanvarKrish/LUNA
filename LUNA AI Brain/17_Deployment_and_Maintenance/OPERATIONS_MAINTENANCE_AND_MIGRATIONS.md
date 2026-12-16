# OPERATIONS, MAINTENANCE, AND MIGRATIONS

> **Decision Status:** `PROPOSED` (Lifecycle Operations & Data Portability)

---

## 1. Database & Schema Migrations

- Every SQLite schema change uses forward-only, numbered SQL migration scripts tracked via `PRAGMA user_version` / `schema_migrations` table.
- **Pre-Migration Auto-Backup:** Before applying any schema migration on app upgrade, LUNA creates a timestamped backup copy of the SQLite database (`luna.db.bak-<version>`) so failed migrations roll back cleanly without losing user notes, tasks, or memories.

---

## 2. Model Cache & Disk Maintenance

On a **512 GB SSD** (currently `236 Gi` free on the dev machine), local AI weights easily reach 25–40 GB:
- **Storage Inspector UI:** Displays exact disk usage broken down by Ollama models, HF voice caches, Playwright browser binary, LUNA SQLite DB, and rotated logs.
- **Safe Cleanup Actions (User-Initiated):**
  - Clear stale `.incomplete` download fragments in HF cache.
  - Prune unused model caches or rotated logs.
  - Reclaim SQLite free pages (`VACUUM`) after large memory/document deletions.

---

## 3. Export, Backup & Clean Uninstall

- **User Data Export:** Export notes (Markdown), tasks/reminders (JSON/ICS), and conversation history locally in human-readable formats—preventing lock-in.
- **Complete Uninstall / Wipe:** Provide a clear "Reset / Erase LUNA Data" option removing LUNA's app support SQLite DB, vector indexes, Keychain entries, and logs, while asking separately before deleting shared Ollama/Hugging Face caches that other apps (like VoiceStudio) may still use!

---

## 4. Related Documentation

- [PACKAGING_DISTRIBUTION_AND_UPDATES.md](./PACKAGING_DISTRIBUTION_AND_UPDATES.md) — Installer and upgrade flow.
- [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md) — SQLite schema & migration foundations.
- [OBSERVABILITY_LOGGING_AND_RELIABILITY.md](../15_Testing_and_Quality/OBSERVABILITY_LOGGING_AND_RELIABILITY.md) — Log rotation & diagnostics.
- [PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md](../09_Security_and_Privacy/PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md) — Data deletion guarantees.
