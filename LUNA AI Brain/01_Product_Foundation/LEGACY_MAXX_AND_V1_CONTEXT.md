# LEGACY MAXX AND LUNA v1 CONTEXT

> **Decision Status:** `LEGACY` (Historical Context Only — **NOT** Approved Architecture for Rebuilt LUNA)  
> **Repository Verification (`VERIFIED`):** No MAXX or LUNA v1 source files exist in `/Users/krishnandanvar/Documents/LUNA`. All details below are preserved strictly from the project owner's historical brief.

---

## 1. Purpose of This Document

LUNA has an earlier project history under the name **MAXX** and an earlier **LUNA v1** iteration. This document preserves that historical context so future contributors and AI agents:
1. Understand why certain technologies appear in older discussions.
2. Preserve all original user-facing capabilities rather than accidentally dropping them.
3. **Do not mistakenly reuse deprecated architectural assumptions** (such as mandatory cloud Gemini calls or flat JSON persistence).

---

## 2. Historical Timeline (As Provided in Project Context)

| Era | Name | Status | Known Characteristics | Repository Evidence |
|---|---|---|---|---|
| **Earlier Concept** | **MAXX** | `LEGACY` | Original project name prior to renaming to LUNA | Mentioned in owner brief; no files in workspace |
| **Older Prototype** | **LUNA v1** | `LEGACY` | Explored React, TypeScript, Vite, Tauri, Python, JSON file storage, and Gemini API integration | Mentioned in owner brief; no source files in `/Users/krishnandanvar/Documents/LUNA` |
| **Current Rebuild** | **LUNA (Local-First)** | `CONFIRMED` Direction / Planning Stage | Clean greenfield repository (`7663362`); local-first AI, voice-first, modular 16-subsystem design | `/Users/krishnandanvar/Documents/LUNA` (`LICENSE`, `README.md`, `LUNA AI Brain/`) |

---

## 3. What Was Learned & What Changes in Rebuilt LUNA

### 3.1 Preserved Intentions (Carried Forward)
- Desktop-first assistant experience with modern responsive UI.
- Broad practical utility across computer control, automation, files, screen understanding, system monitoring, media, productivity, gaming hub, and plugins.
- Combining a rich desktop UI layer with a capable system/AI backend.

### 3.2 Superseded Legacy Patterns (Explicitly Rejected for Core)

| Legacy v1 Pattern | Status | Why It Does Not Meet Rebuilt LUNA Requirements | Rebuilt LUNA Direction |
|---|---|---|---|
| **Gemini API as core AI brain** | `LEGACY` (Rejected for Core) | Violates `CONFIRMED` local-first, offline-capable, no-mandatory-cloud rule; exposes private desktop context to external servers | Local inference via existing local models (`qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest`) and local voice stack |
| **Flat JSON file storage for memory/state** | `LEGACY` (Superseded) | Lacks transactional safety, concurrent read/write integrity, full-text search, and vector/semantic retrieval | Structured local database (`PROPOSED`: SQLite + FTS5 + vector index) with migrations & backups |
| **Ad-hoc prototype coupling** | `LEGACY` | Harder to enforce strict permission boundaries, verification, and 16 GB RAM model lifecycle | Explicit 16-subsystem conceptual architecture with Security & Permission Broker |

---

## 4. Candidate Carry-Over Technologies (Still `UNDECIDED`)

Some technologies explored in v1 (e.g., **Tauri, React, TypeScript, Vite, Python**) remain *candidates* in the rebuilt evaluation ([TECHNOLOGY_STACK_EVALUATION.md](../11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md)). However:
- Their appearance in v1 does **not** make them automatically approved for the rebuilt LUNA.
- Each must be evaluated cleanly against Tauri 2, Rust vs Python boundaries, IPC latency, voice pipeline integration, and 16 GB memory overhead.

---

## 5. Missing Historical Artifacts (`Unknowns`)

Because `/Users/krishnandanvar/Documents/LUNA` was initialized freshly on 2026-12-17, the following legacy details are **unavailable in the workspace**:
- Exact UI components, prompts, or Python endpoints from LUNA v1.
- Exact schema of the legacy JSON storage.
- Any specific feature behaviors implemented under MAXX or LUNA v1 beyond the 15-feature catalog in Section 4 of the master brief.

If the owner later imports legacy reference files or archives, they should be placed in an explicitly marked `legacy/` reference folder or documented in [CHANGELOG.md](../CHANGELOG.md) without overriding local-first rules.

---

## 6. Related Documentation

- [PROJECT_CONTEXT.md](../PROJECT_CONTEXT.md) — Verified current workspace status.
- [PRODUCT_VISION.md](./PRODUCT_VISION.md) — Rebuilt local-first vision.
- [TECHNOLOGY_STACK_EVALUATION.md](../11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md) — Fresh evaluation of all tech candidates.
- [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md) — Why SQLite replaces legacy JSON storage.
- [DECISION_LOG.md](../19_Decisions_and_Planning/DECISION_LOG.md) — `DEC-003` and `DEC-009` recording legacy rejections.
