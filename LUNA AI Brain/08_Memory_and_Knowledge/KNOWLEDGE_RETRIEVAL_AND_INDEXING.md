# KNOWLEDGE RETRIEVAL AND INDEXING

> **Decision Status:** `PROPOSED` (Hybrid RAG Pipeline) | `UNDECIDED` (Embedding Model & `sqlite-vec` Final Sign-Off, `OQ-08`, `OQ-15`)

---

## 1. Subsystem Overview

The **Knowledge Retrieval Engine** turns local folders, notes, PDFs, and past conversations into fast, offline-searchable context for LUNA—combining deterministic **SQLite FTS5 lexical search** with **local semantic vector search** via Reciprocal Rank Fusion (RRF).

---

## 2. Incremental Indexing Pipeline

1. **Scope Filtering:** Only walks directories explicitly added by the user; obeys `.gitignore` / `.lunaignore` and excludes binaries, `node_modules`, `.git`, and credential files (`.env`, `.pem`, `.key`).
2. **Hash-Based Change Detection:** Computes `sha256` (or `mtime + size` fast check followed by `sha256`) and skips unchanged files so re-indexing takes milliseconds.
3. **Structure-Aware Chunking:**
   - Markdown / Docs: Split by headings first, then target ~350–500 tokens with ~50-token overlap.
   - PDFs: Preserve `page_number` metadata on every chunk for exact citations.
4. **Dual Indexing:**
   - Insert chunk text into **SQLite FTS5** virtual table (always available, zero extra model RAM).
   - Generate dense embedding via compact local embedding model (once approved per `OQ-15`) and store in **`sqlite-vec`** virtual table.

---

## 3. Hybrid Query & Ranking Flow

```mermaid
flowchart LR
    Q["User Query"] --> LEX["SQLite FTS5 (BM25)\nExact Terms, Filenames, Codes"]
    Q --> EMB["Local Embedding Model"] --> VEC["sqlite-vec (Cosine/L2)\nSemantic Similarity"]
    LEX --> RRF["Reciprocal Rank Fusion (RRF)\n+ Recency / Folder Boost"]
    VEC --> RRF
    RRF --> PRUNE["Token Budget Pruner\n(Top K Chunks <= Prompt Cap)"]
    PRUNE --> PROMPT["LLM Prompt Context\n(Untrusted Reference Tags + Citations)"]
```

- **Graceful Degradation:** If semantic embeddings are disabled (low-RAM mode or before embedding model `OQ-15` is chosen), **FTS5 lexical search still works 100% natively**.
- **Citation Integrity:** Every retrieved chunk injects `[source: /path/to/file.pdf, page: 4]` so LUNA cites verifiable local files.

---

## 4. Related Documentation

- [MEMORY_ARCHITECTURE.md](./MEMORY_ARCHITECTURE.md) — Four-tier memory model.
- [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](./LOCAL_STORAGE_AND_DATABASE_SCHEMA.md) — Exact SQLite + FTS5 + `sqlite-vec` tables.
- [FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md](../07_Automation_Engine/FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md) — PDF/DOCX text extractors feeding chunks.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-08` (storage stack) & `OQ-15` (embedding model).
