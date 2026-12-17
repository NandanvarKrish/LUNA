# AGENTS.md — Instructions for AI Coding Agents Working on LUNA

> **Status:** `CONFIRMED` (Governance & Agent Workflow Rules)  
> **Applies To:** All AI coding agents, research agents, architecture assistants, and automated tools operating in `/Users/krishnandanvar/Documents/LUNA`.

---

## 1. Purpose of This File

This document defines mandatory rules for any AI agent reading or modifying the LUNA project. **LUNA AI Brain** is the authoritative source of truth for LUNA's requirements, architecture, constraints, and decision status. Future agents must align with this documentation rather than inventing requirements or reverting to legacy designs.

---

## 2. Mandatory Onboarding Reading Order

Before planning, editing code, installing packages, or proposing architectural changes, every AI agent **MUST** read these five files in order:

1. [AGENTS.md](./AGENTS.md) *(this file)* — Operating rules and invariants.
2. [MASTER_PLAN.md](./MASTER_PLAN.md) — Consolidated authoritative master plan and current readiness assessment.
3. [MASTER_INDEX.md](./MASTER_INDEX.md) — Complete map of all documentation.
4. [PROJECT_CONTEXT.md](./PROJECT_CONTEXT.md) — Current repo state, verified hardware/assets, and non-negotiable constraints.
5. [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) — What is `CONFIRMED` vs `PROPOSED` vs `UNDECIDED` vs `LEGACY`.
6. [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Questions that require explicit owner approval before implementation decisions are made.

For subsystem-specific work, also read the relevant feature specification in `02_Feature_Documentation/`, its architecture file, [SECURITY_ARCHITECTURE.md](./09_Security_and_Privacy/SECURITY_ARCHITECTURE.md), and [RESOURCE_MANAGEMENT.md](./12_Local_Infrastructure/RESOURCE_MANAGEMENT.md).

---

## 3. Current Project Stage & Boundaries

- **Current Stage:** Planning and Architecture Documentation (`CONFIRMED` constraint: complete planning and architecture before writing product code).
- **Do Not Start Coding Unprompted:** Unless the project owner explicitly approves transitioning to an implementation phase and resolves the blocking decisions in [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md), do **not** scaffold application code, install dependencies, download AI models, or implement features.
- **Current Repo State:** Only `LICENSE`, root `README.md`, and `LUNA AI Brain/` exist. There is no legacy codebase in this repository.

---

## 4. Non-Negotiable Product Invariants (`CONFIRMED`)

Never violate or silently alter these confirmed requirements without explicit owner permission:

1. **Local-First Core:** All core AI reasoning, routing, voice processing, vision/OCR, memory retrieval, and automation orchestration must run locally.
2. **No Mandatory Cloud AI:** Never introduce OpenAI, Anthropic, Gemini API, or Ollama `:cloud` tags as a required dependency for LUNA's core functions.
3. **Offline Operation:** Core desktop assistant workflows must function offline. Internet tools (`02_Feature_Documentation/FEATURE_INTERNET_TOOLS.md`) are strictly optional enhancements.
4. **Voice-First + Multimodal:** Preserve voice-first interaction while keeping text and visual GUI interactions first-class.
5. **No Duplicate Model Downloads:** Always inspect existing local Ollama models and Hugging Face caches ([LOCAL_AI_MODELS.md](./12_Local_Infrastructure/LOCAL_AI_MODELS.md)) and benchmark existing assets before recommending or pulling additional weights.
6. **16 GB Unified Memory Respect:** Design for the owner's Apple M5 16 GB unified memory budget; avoid simultaneous loading of multiple heavy models (prefer 1–2 concurrent models max).
7. **Zero False Completion Claims:** LUNA—and any agent building LUNA—must verify outcomes before claiming success and explicitly report failures, uncertainties, or unverified behavior.
8. **Legacy Separation:** Do **not** treat legacy MAXX or older LUNA v1 choices (JSON storage, mandatory Gemini API, earlier unverified stack assumptions) as approved architecture.

---

## 5. Respecting Decision Statuses

Never promote a `PROPOSED` or `UNDECIDED` item to `CONFIRMED` on your own:

- Check [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) and [TECHNOLOGY_STACK_EVALUATION.md](./11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md) before assuming any framework (Tauri 2, FastAPI, Python, Rust, Ollama, MLX, llama.cpp, SQLite-vec, Playwright, etc.) is approved.
- If a task depends on an `UNDECIDED` choice (e.g., product identity, backend language split, local inference runtime, vector index), stop and ask the owner or present options grounded in `OPEN_QUESTIONS.md`.

---

## 6. How to Navigate & Update Documentation

- **Finding Documents:** Use [MASTER_INDEX.md](./MASTER_INDEX.md) or [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](./10_System_Architecture/KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md).
- **Keeping the Brain Current:** Whenever requirements, architecture, schemas, model selections, or feature behavior change:
  1. Update the affected feature/architecture document(s).
  2. Record any new or changed decision in [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md).
  3. Close resolved items in [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) or add newly discovered blockers.
  4. Append an entry to [CHANGELOG.md](./CHANGELOG.md).
  5. Update [MASTER_INDEX.md](./MASTER_INDEX.md) if files are added, renamed, or removed.
  6. Ensure all relative Markdown links remain valid and no orphan documents are created.

---

## 7. Engineering, Security, and Verification Rules (When Implementation Begins)

1. **Preserve Architectural Boundaries:** Respect the 16-subsystem boundaries in [SYSTEM_ARCHITECTURE.md](./10_System_Architecture/SYSTEM_ARCHITECTURE.md). Do not bypass the Security & Permission Engine when adding OS control, file mutation, shell execution, package management, or plugin calls.
2. **Verify Every Action and Implementation:**
   - Run the relevant unit, integration, contract, and verification suites documented in [TESTING_STRATEGY.md](./15_Testing_and_Quality/TESTING_STRATEGY.md).
   - Never report mocked or skipped tests as full end-to-end verification.
   - Never claim an external tool, VoiceStudio API, OS accessibility hook, or model snapshot works unless directly executed and verified.
3. **Honest Reporting:** If a component is stubbed, partially implemented, platform-limited (e.g., macOS-only vs Windows/Linux), or untested, state that explicitly.

---

## 8. Related Documentation

- [README.md](./README.md) — Entry point for LUNA AI Brain.
- [MASTER_INDEX.md](./MASTER_INDEX.md) — Complete file-by-file documentation directory.
- [PROJECT_CONTEXT.md](./PROJECT_CONTEXT.md) — Complete standalone project context and local asset facts.
- [CHANGELOG.md](./CHANGELOG.md) — Documentation and project history.
- [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) — Confirmed, proposed, undecided, and legacy decisions.
- [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Unresolved architectural and product questions.
- [ASSUMPTIONS_AND_CONSTRAINTS.md](./19_Decisions_and_Planning/ASSUMPTIONS_AND_CONSTRAINTS.md) — Explicit technical and product constraints.
- [TESTING_STRATEGY.md](./15_Testing_and_Quality/TESTING_STRATEGY.md) — Required verification standards before claiming completion.
