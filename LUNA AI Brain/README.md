# LUNA AI Brain

> **Status:** Architecture & Planning Stage (`PROPOSED` / `UNDECIDED` pending owner review; core principles `CONFIRMED`)  
> **Repository State:** Clean greenfield rebuild (`LICENSE` and root `README.md` only; no LUNA runtime code implemented yet)  
> **Primary Entry Point:** Start with [MASTER_PLAN.md](./MASTER_PLAN.md), [PROJECT_CONTEXT.md](./PROJECT_CONTEXT.md), [AGENTS.md](./AGENTS.md), and [MASTER_INDEX.md](./MASTER_INDEX.md)

---

## What Is LUNA AI Brain?

**LUNA AI Brain** is the permanent, interconnected product, architecture, AI/ML, systems, and planning knowledge base for **LUNA** (formerly **MAXX**). It serves as the single source of truth for the project owner, software engineers, systems architects, and AI coding agents.

LUNA is being designed as a **local-first, privacy-conscious, voice-first AI desktop assistant**—and potentially an **AI Operating Layer** or **AI-native Computing Environment**—that runs core intelligence locally without making cloud AI a mandatory dependency.

---

## Quick Navigation for First-Time Readers

| Audience | Recommended Reading Order |
|---|---|
| **Project Owner** | [PROJECT_CONTEXT.md](./PROJECT_CONTEXT.md) → [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) → [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) → [DEVELOPMENT_ROADMAP.md](./16_Development_Roadmap/DEVELOPMENT_ROADMAP.md) |
| **AI Coding Agents** | [AGENTS.md](./AGENTS.md) → [MASTER_INDEX.md](./MASTER_INDEX.md) → [PROJECT_CONTEXT.md](./PROJECT_CONTEXT.md) → [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) → [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) |
| **Software & Systems Architects** | [SYSTEM_ARCHITECTURE.md](./10_System_Architecture/SYSTEM_ARCHITECTURE.md) → [TECHNOLOGY_STACK_EVALUATION.md](./11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md) → [SECURITY_ARCHITECTURE.md](./09_Security_and_Privacy/SECURITY_ARCHITECTURE.md) |
| **AI / ML & Voice Engineers** | [AI_ARCHITECTURE.md](./03_AI_Intelligence/AI_ARCHITECTURE.md) → [LOCAL_AI_MODELS.md](./12_Local_Infrastructure/LOCAL_AI_MODELS.md) → [VOICE_ARCHITECTURE.md](./04_Voice_Intelligence/VOICE_ARCHITECTURE.md) → [RESOURCE_MANAGEMENT.md](./12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) |
| **Product & Feature Engineers** | [PRODUCT_VISION.md](./01_Product_Foundation/PRODUCT_VISION.md) → [COMPLETE_FEATURE_CATALOG.md](./02_Feature_Documentation/COMPLETE_FEATURE_CATALOG.md) → [FEATURE_PRIORITIZATION.md](./02_Feature_Documentation/FEATURE_PRIORITIZATION.md) |

---

## Confirmed Core Guardrails

The following non-negotiable rules govern every document and future engineering decision in this repository:

1. **Desktop Application:** LUNA is built as a native-feeling desktop application (current development environment: macOS on Apple Silicon M5, 16 GB unified memory).
2. **Local-First Core AI:** Core intelligence, reasoning, routing, vision, voice, and memory must execute locally; cloud AI must never be a mandatory dependency.
3. **Optional Internet:** Internet access is permitted for explicit online capabilities (web search, browsing, downloads) without compromising offline core operation.
4. **Voice-First + Multimodal:** Voice is a primary interaction channel alongside full text and visual UI controls.
5. **Truthfulness & Action Verification:** LUNA must never falsely claim an action succeeded; outcomes must be verified and failures/uncertainties reported honestly.
6. **Plan Before Building:** Architecture, technology selection, and owner decisions must be finalized before implementation begins.
7. **Reuse & Benchmark Existing Assets:** Evaluate and benchmark already-present local Ollama and Hugging Face models before downloading duplicate or new weights.

---

## Documentation Structure

```text
LUNA AI Brain/
├── README.md                          # Main entry point (this file)
├── MASTER_INDEX.md                    # Complete index linking every Markdown file
├── MASTER_PLAN.md                     # Consolidated authoritative master plan
├── OWNER_ARCHITECTURE_REVIEW.md       # Phase 28 Gate review & owner approval checklist
├── OWNER_DECISION_PACKET.md           # Concise 5-group owner decision packet
├── FINAL_INITIALIZATION_BLUEPRINT.md  # Implementation-ready greenfield blueprint
├── INITIALIZATION_SEQUENCE.md         # Deterministic startup, IPC & shutdown order
├── INITIALIZATION_ACCEPTANCE_CRITERIA.md # Phase 1 unit, integration, security tests
├── INITIALIZATION_READINESS_CHECKLIST.md # Pre-code go/no-go gate checklist
├── PROJECT_CONTEXT.md                 # Standalone project brief & current state
├── AGENTS.md                          # Mandatory instructions for AI coding agents
├── CHANGELOG.md                       # Documentation & decision history
├── 01_Product_Foundation/             # Vision, identity options, users, legacy MAXX context
├── 02_Feature_Documentation/          # Feature catalog, prioritization, 15 full specs
├── 03_AI_Intelligence/                # Reasoning, routing, personality, tool calling
├── 04_Voice_Intelligence/             # Wake word, STT, TTS, VAD, VoiceStudio/OmniVoice
├── 05_Vision_System/                  # Screen capture, OCR, VQA, UI grounding
├── 06_Computer_Control/               # Accessibility APIs, OS automation, media/app control
├── 07_Automation_Engine/              # Workflows, triggers, schedules, file processing
├── 08_Memory_and_Knowledge/           # Short/long-term memory, RAG, SQLite storage
├── 09_Security_and_Privacy/           # Zero-trust permissions, sandboxing, audit logs
├── 10_System_Architecture/            # 16 subsystems, data flows, knowledge graph
├── 11_Technology_Stack/               # Stack evaluation (all candidates UNDECIDED)
├── 12_Local_Infrastructure/           # Model inventory, benchmarks, 16 GB RAM budget
├── 13_UI_UX/                          # Multimodal desktop UX, transparency, accessibility
├── 14_Integrations_and_Plugins/       # Plugin sandbox, browser tools, OS adapters
├── 15_Testing_and_Quality/            # Test strategy, AI/voice/action verification
├── 16_Development_Roadmap/            # Proposed 28-phase planning roadmap
├── 17_Deployment_and_Maintenance/     # Packaging, updates, model cache management
├── 18_Research_and_References/        # Technical research & shared glossary
└── 19_Decisions_and_Planning/         # Decision log, open questions, constraints
```

---

## Status Vocabulary

Every document in **LUNA AI Brain** explicitly marks claims using standardized labels:

- **`CONFIRMED`** — Explicitly decided by the project owner.
- **`PROPOSED`** — Recommended by architecture/planning analysis, awaiting owner approval.
- **`UNDECIDED`** — Requires an explicit owner decision.
- **`FUTURE`** — Intended for post-MVP or long-term expansion.
- **`LEGACY`** — Belongs to MAXX or the earlier Gemini/JSON prototype; preserved for context only.
- **`IMPLEMENTED`** — Supported by actual verified implementation in this repository.
- **`VERIFIED`** — Validated through direct inspection or test execution.

---

## Related Documentation

- [MASTER_INDEX.md](./MASTER_INDEX.md) — Complete directory of all 93 files in LUNA AI Brain.
- [MASTER_PLAN.md](./MASTER_PLAN.md) — Single authoritative consolidated master plan (36 sections).
- [OWNER_ARCHITECTURE_REVIEW.md](./OWNER_ARCHITECTURE_REVIEW.md) — Phase 28 Gate review, recommendations & approval checklist.
- [OWNER_DECISION_PACKET.md](./OWNER_DECISION_PACKET.md) — Concise 5-group owner decision packet.
- [FINAL_INITIALIZATION_BLUEPRINT.md](./FINAL_INITIALIZATION_BLUEPRINT.md) — Final greenfield initialization blueprint.
- [PROJECT_CONTEXT.md](./PROJECT_CONTEXT.md) — Full standalone project context, hardware inventory, and asset verification.
- [AGENTS.md](./AGENTS.md) — Rules and workflows for AI coding agents working in this workspace.
- [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](./10_System_Architecture/KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md) — Visual Mermaid map of how all documentation domains interconnect.
- [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) — Master log of confirmed, proposed, undecided, and legacy decisions.
- [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Unresolved owner decisions required before coding begins.
- [GLOSSARY.md](./18_Research_and_References/GLOSSARY.md) — Shared technical and product terminology reference.
