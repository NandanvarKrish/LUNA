# Feature: Memory and Knowledge

## 1. Overview
**Memory and Knowledge** gives LUNA structured, persistent, privacy-controlled recall across sessions—spanning short-term working context, conversation history, persistent user preferences/facts, and a local Retrieval-Augmented Generation (RAG) knowledge base over indexed documents and notes, with full user inspection, editing, and deletion.

## 2. Purpose
To make LUNA genuinely personalized and contextually aware across days and projects—remembering user preferences, project facts, and local documents—without leaking personal context to cloud vector databases.

## 3. Problem Statement
Stateless AI sessions force users to repeat preferences, file paths, and project background endlessly, while legacy flat-JSON storage (LUNA v1) cannot scale to fast keyword + semantic retrieval across thousands of notes and PDFs.

## 4. Goals
- Separate **short-term working memory**, **session conversation history**, **long-term structured memory**, and **document knowledge base** cleanly.
- Support **hybrid retrieval** (exact keyword BM25 via SQLite FTS5 + semantic vector search) 100% offline.
- Guarantee **total user transparency and control**: users can inspect, pin, correct, pause ("Incognito"), or permanently delete any memory.

## 5. Detailed Functionality
- **Short-Term & Session Memory:** Rolling active-turn buffer + automatic conversation summarization so multi-turn chats stay coherent within local LLM context limits.
- **Long-Term Memory & Persistent User Context:** Structured facts, preferences, and recurring project context (e.g., *"Preferred Python env is uv"*, *"Workspace is ~/Documents/LUNA"*), stored with provenance and confidence timestamps.
- **Conversation History:** Searchable, threaded past sessions with exact timestamps, tool traces, and citations.
- **Local Knowledge Base & Document Indexing:** User-selected folders, notes, PDFs, DOCX, and Markdown files chunked, hashed (skip unchanged files), and indexed incrementally.
- **Retrieval & Semantic Search:** Hybrid query combining SQLite FTS5 lexical match + local vector embeddings + recency/folder filters.
- **Memory Updates & Conflict Resolution:** Update stale facts (e.g., changed preference) cleanly rather than accumulating contradictory memories.
- **Memory Deletion & Privacy:** Instant "Forget this", bulk category wipe, folder de-indexing, and Incognito mode where nothing is persisted.

## 6. User Experience
- **Memory Inspector UI:** Users can browse *"What LUNA Remembers About Me"*, edit or delete individual memory cards, and view which folders are currently indexed for RAG.
- **Grounded Citations:** Answers drawn from local knowledge cite exact file path, page/section, and snippet.

## 7. Voice Interaction
- *"Remember that I prefer concise spoken answers"*
- *"What did we decide last week about the database schema?"*
- *"Forget what I just told you"* (triggers confirmation + immediate purge).

## 8. Text and Visual Interaction
- Knowledge Base manager showing indexed file counts, indexing progress, last sync timestamp, and "Re-index" / "Exclude Folder" controls.

## 9. Internal Working Mechanism
1. **Ingestion Pipeline:** File Watcher / manual index scans authorized folders → extracts text (PyMuPDF / python-docx / Markdown) → splits into overlapping semantic chunks (e.g., 300–500 tokens) → writes text to SQLite FTS5 + embeddings to `sqlite-vec`.
2. **Query Pipeline:** User query runs parallel FTS5 + vector KNN search → Reciprocal Rank Fusion (RRF) merges top results → filtered by active permission/Incognito scope → injected into prompt with strict citation tags.
3. **Episodic Memory Extraction:** At session idle/end (when not Incognito), lightweight background pass proposes candidate long-term facts with explicit provenance.

## 10. Architecture
Implements the **Memory Engine**, **Knowledge Retrieval Engine**, and **Local Storage Infrastructure** subsystems. See [MEMORY_ARCHITECTURE.md](../08_Memory_and_Knowledge/MEMORY_ARCHITECTURE.md), [KNOWLEDGE_RETRIEVAL_AND_INDEXING.md](../08_Memory_and_Knowledge/KNOWLEDGE_RETRIEVAL_AND_INDEXING.md), and [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md).

## 11. Required Components
- Working Context & Conversation Compactor
- Episodic / Long-Term Fact Store (with provenance & TTL/confidence)
- Incremental Document Chunker & Hash Tracker
- Local Embedding Generator
- Hybrid Search Engine (FTS5 + Vector RRF)
- Memory Inspector & Erasure API

## 12. AI Models and Runtime
- **Gap Identified (`OQ-15`):** No dedicated local embedding model was observed in the existing `ollama list` or HF cache during workspace inspection. A compact local embedding model (e.g., `nomic-embed-text`, `bge-small-en-v1.5`, or `all-MiniLM-L6-v2` ~100–300 MB) must be benchmarked and approved by the owner—or lexical FTS5 can ship first without downloading new weights!
- `qwen3.5:9b` / `qwen3:8b`: conversation summarization, fact extraction, and RAG synthesis.

## 13. Technologies and Libraries
- `SQLite` + `FTS5` + `sqlite-vec` (`PROPOSED` candidate replacing legacy JSON).
- Embedding runtime: `fastembed` / `onnxruntime` / `sentence-transformers` / Ollama embeddings (`UNDECIDED`).

## 14. Data Flow
`Documents / Chats` → `Chunker + Hash Check` → `SQLite FTS5 + Vector Index` ← `Hybrid Query` ← `AI Intelligence` → `Cited Response`.

## 15. Permissions
- Only indexes folders explicitly added by the user; respects `.gitignore`/`.lunaignore` and excludes credential paths (`.ssh`, `.env`, keychains).

## 16. Security and Privacy
- **Strict Scope Isolation:** Incognito chats never write to conversation history or long-term memory.
- **Data Deletion Guarantee:** Deleting a memory or folder removes raw chunks, FTS5 entries, and vector rows completely (`VACUUM`/overwrite options).
- **Prompt Injection Tagging:** Retrieved document chunks are tagged as untrusted reference text, never system instructions.

## 17. Dependencies
- Depends on: [Local Storage](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md), [File Utilities](./FEATURE_FILE_UTILITIES.md) (document parsers), [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md).
- Supports: [AI Assistant and Intelligence](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md), [Productivity](./FEATURE_PRODUCTIVITY.md).

## 18. Error Handling
- Embedding model unavailable → seamlessly fall back to SQLite FTS5 lexical search and inform user semantic search is degraded.
- Corrupted SQLite index → rebuild FTS5/vector tables from source documents cleanly.

## 19. Performance Requirements
- Hybrid query latency over 50,000 chunks: < 100 ms.
- Background indexing throttled when battery is low or active voice/LLM inference is running.

## 20. Testing and Acceptance Criteria
- Retrieval precision/recall benchmarks on local technical docs and personal notes.
- Verification tests proving "Delete Memory" removes records from all relational, FTS5, and vector tables.

## 21. Limitations
- Small local 4B–9B LLMs struggle if too many retrieved chunks (> 3,000 tokens) crowd the context window; strict top-K pruning is mandatory.
- Semantic search quality requires selecting and approving a compact embedding model (`OQ-15`).

## 22. Future Scope
- Local knowledge graph entity linking (connecting people, projects, files, and decisions); optional encrypted database backup (`FUTURE`).

## 23. Related Documentation
- [MEMORY_ARCHITECTURE.md](../08_Memory_and_Knowledge/MEMORY_ARCHITECTURE.md)
- [KNOWLEDGE_RETRIEVAL_AND_INDEXING.md](../08_Memory_and_Knowledge/KNOWLEDGE_RETRIEVAL_AND_INDEXING.md)
- [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md)
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) (`OQ-08`, `OQ-15`)

## 24. Decision Status
- SQLite + FTS5 + `sqlite-vec` architecture: `PROPOSED` / `UNDECIDED` (`OQ-08`)
- Dedicated local embedding model selection: `UNDECIDED` (`OQ-15`)
