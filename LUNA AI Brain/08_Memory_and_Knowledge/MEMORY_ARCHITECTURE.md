# MEMORY ARCHITECTURE

> **Decision Status:** `PROPOSED` (Four-Tier Memory Model) | `CONFIRMED` (Local Storage, User Deletion Control, Legacy JSON Superseded) | `UNDECIDED` (Exact Embedding Model, `OQ-15`)

---

## 1. Subsystem Overview

The **Memory Engine** manages everything LUNA knows across time—from the active utterance turn to multi-year local knowledge—while keeping strict boundaries between ephemeral context, verified user facts, and untrusted external documents.

---

## 2. Four-Tier Memory Hierarchy (`PROPOSED`)

| Tier | Scope & Lifespan | Contents | Storage Medium | Privacy / User Control |
|---|---|---|---|---|
| **1. Short-Term Working Context** | Single active request / turn | Current prompt, active app/window metadata, tool observations, ephemeral screenshot OCR | Volatile RAM only | Discarded immediately after turn |
| **2. Session & Conversation Memory** | Active & saved chat threads | Turn-by-turn messages, rolling thread summaries, tool execution badges, citations | SQLite (`conversations`, `messages`) | Disabled in **Incognito Mode**; individually deletable |
| **3. Long-Term Structured Memory** | Cross-session persistent context | User preferences, workspace paths, recurring project facts, explicit *"Remember..."* items | SQLite (`memories` + FTS5 + optional vector) | Inspectable, editable, pinned/expirable, deletable in Memory Inspector |
| **4. Local Knowledge Base (RAG)** | Indexed user files & notes | Chunked PDFs, DOCX, Markdown notes, local docs | SQLite (`documents`, `chunks`, FTS5, `sqlite-vec`) | Folder allowlist only; instant de-indexing & purge |

---

## 3. Memory Lifecycle & Anti-Drift Safeguards

```mermaid
flowchart LR
    TURN["Completed Conversation Turn"] --> INC{"Incognito Mode?"}
    INC -->|Yes| DROP["Discard (Zero DB Writes)"]
    INC -->|No| SAVE["Persist Message in SQLite"]
    SAVE --> COMP{"Context Near Cap?"}
    COMP -->|Yes| SUM["Rolling Session Summary"]
    SAVE --> EXT["Periodic / Explicit Fact Extraction"]
    EXT --> DEDUP["Conflict & Supersede Check\n(Update Old Fact vs Append Duplicate)"]
    DEDUP --> MEM["Long-Term Memory Table\n(With Source Turn ID & Timestamp)"]
```

- **Provenance Mandatory:** Every inferred long-term fact stores `source_conversation_id` and `created_at` so users can trace *why* LUNA remembers something.
- **No Silent Contradictions:** Updating a preference (e.g., *"Actually I switched to dark mode"*) marks the superseded memory inactive rather than feeding conflicting memories into prompts.

---

## 4. Related Documentation

- [FEATURE_MEMORY_AND_KNOWLEDGE.md](../02_Feature_Documentation/FEATURE_MEMORY_AND_KNOWLEDGE.md) — Full 24-section feature spec.
- [KNOWLEDGE_RETRIEVAL_AND_INDEXING.md](./KNOWLEDGE_RETRIEVAL_AND_INDEXING.md) — Hybrid FTS5 + vector retrieval pipeline.
- [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](./LOCAL_STORAGE_AND_DATABASE_SCHEMA.md) — Relational, FTS5, and vector schema design.
- [LEGACY_MAXX_AND_V1_CONTEXT.md](../01_Product_Foundation/LEGACY_MAXX_AND_V1_CONTEXT.md) — Why SQLite replaces v1 flat JSON storage.
- [PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md](../09_Security_and_Privacy/PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md) — Deletion guarantees & untrusted RAG chunks.
