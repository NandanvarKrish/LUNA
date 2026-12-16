# LOCAL STORAGE AND DATABASE SCHEMA

> **Decision Status:** `PROPOSED` (SQLite + FTS5 + `sqlite-vec`) | `UNDECIDED` (Final Approval, `OQ-08`) | `LEGACY` (Flat JSON Rejected)

---

## 1. Purpose

Defines **Local Storage Infrastructure**—replacing LUNA v1's fragile flat JSON files with a single-file, ACID-compliant **SQLite** database (WAL mode enabled) combining relational metadata, FTS5 full-text indexes, and local vector embeddings (`sqlite-vec` candidate), alongside OS Keychain for secrets.

---

## 2. Why SQLite Replaces Legacy JSON Storage

| Criterion | Legacy v1 JSON Files (`LEGACY`) | Proposed SQLite + FTS5 + `sqlite-vec` |
|---|---|---|
| **Concurrency & Crash Safety** | Partial writes risk corrupting whole file | ACID transactions + WAL mode |
| **Search Performance** | Full linear scan in RAM | Indexed B-tree + BM25 FTS5 + ANN/KNN vector |
| **Memory Footprint** | Must load entire JSON into memory | Streams queried rows only (ideal for 16 GB RAM) |
| **Schema Evolution** | Ad-hoc manual migrations | Versioned SQL migrations (`PRAGMA user_version` / migration table) |

---

## 3. Proposed Core Schema Map (`PROPOSED`)

| Domain | Core Tables | Purpose |
|---|---|---|
| **Conversations** | `conversations`, `messages`, `message_attachments` | Threads, incognito exclusion, rolling summaries, tool-call JSON payloads |
| **Long-Term Memory** | `memories`, `memories_fts`, `memories_vec` | User preferences/facts, provenance (`source_msg_id`), active/superseded flag |
| **Knowledge Base** | `indexed_roots`, `documents`, `doc_chunks`, `doc_chunks_fts`, `doc_chunks_vec` | Authorized folders, file hashes, page-tagged chunks, hybrid search |
| **Productivity** | `tasks`, `reminders`, `notes`, `notes_fts` | Local tasks, due times, Markdown notes |
| **Automation** | `automations`, `automation_runs`, `automation_steps` | Declarative workflow specs, trigger states, checkpoints, approval pauses |
| **Security & Audit** | `permission_grants`, `audit_log` | Scoped capability grants, append-only security/execution log |
| **File Undo & Assets** | `file_undo_journal`, `model_registry`, `app_settings` | Reversible file-move records, local model metadata/benchmarks, preferences |

---

## 4. Separation of Sensitive Data

- **Secrets & Tokens:** Stored in **OS Keychain** (macOS Keychain / Windows Credential Manager / Linux Secret Service)—never plaintext in SQLite or JSON.
- **Ephemeral Media:** Raw voice PCM audio and screen frames stay in volatile RAM only (never written to SQLite).
- **Optional At-Rest DB Encryption:** Evaluate **SQLCipher** (`PROPOSED` option) if users want passphrase/Keychain-wrapped encryption of the local SQLite file.

---

## 5. Related Documentation

- [MEMORY_ARCHITECTURE.md](./MEMORY_ARCHITECTURE.md) — Conceptual memory tiers stored here.
- [KNOWLEDGE_RETRIEVAL_AND_INDEXING.md](./KNOWLEDGE_RETRIEVAL_AND_INDEXING.md) — FTS5 & `sqlite-vec` query design.
- [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](../11_Technology_Stack/DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md) — Evaluation of SQLite vs alternatives.
- [OPERATIONS_MAINTENANCE_AND_MIGRATIONS.md](../17_Deployment_and_Maintenance/OPERATIONS_MAINTENANCE_AND_MIGRATIONS.md) — Schema migrations, backups, and data wipe.
- [LEGACY_MAXX_AND_V1_CONTEXT.md](../01_Product_Foundation/LEGACY_MAXX_AND_V1_CONTEXT.md) — Legacy JSON rejection context.
