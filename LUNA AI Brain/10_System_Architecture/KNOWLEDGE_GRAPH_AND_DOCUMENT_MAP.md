# KNOWLEDGE GRAPH AND DOCUMENT MAP

> **Status:** `VERIFIED` Documentation Interconnection Map for **LUNA AI Brain** (Phase 1 Foundation `IMPLEMENTED` 2026-12-18)

---

## 1. Purpose

This document visualizes how **all 19 folders and 97 Markdown documents** (including [MASTER_PLAN.md](../MASTER_PLAN.md), [OWNER_ARCHITECTURE_REVIEW.md](../OWNER_ARCHITECTURE_REVIEW.md), [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), and [FINAL_INITIALIZATION_BLUEPRINT.md](../FINAL_INITIALIZATION_BLUEPRINT.md)) in **LUNA AI Brain** connect into a single, non-siloed knowledge graph—ensuring product vision drives features, features map to subsystems, subsystems trace to local infrastructure and security, and unresolved decisions block premature coding.

---

## 2. Master Knowledge Graph (Mermaid)

```mermaid
flowchart LR
    ROOT["Root Entry\nREADME / MASTER_INDEX / MASTER_PLAN / PROJECT_CONTEXT / AGENTS"] --> FOUND["01 Product Foundation\nVision, Identity, Principles, Legacy"]
    ROOT --> GOV["19 Decisions & Planning\nDECISION_LOG, OPEN_QUESTIONS, Constraints"]
    FOUND --> FEAT["02 Feature Documentation\nCatalog, Prioritization & 15 Full Specs"]
    GOV --> FEAT

    FEAT --> AI["03 AI Intelligence\nRouting, Agent Loop, Personality"]
    FEAT --> VOICE["04 Voice Intelligence\nPipeline, VoiceStudio/OmniVoice, Barge-In"]
    FEAT --> VIS["05 Vision System\nCapture, glm-ocr, qwen3-vl"]
    FEAT --> CTRL["06 Computer Control\nTiered Control, macOS/Win/Linux, Media"]
    FEAT --> AUTO["07 Automation Engine\nWorkflows, Triggers, Safe File Ops"]
    FEAT --> MEM["08 Memory & Knowledge\n4-Tier Memory, RAG, SQLite Schema"]
    FEAT --> PLUG["14 Integrations & Plugins\nSandbox, Web Engine, Pkg/Gaming/Prod"]

    AI & VOICE & VIS & CTRL & AUTO & MEM & PLUG --> SEC["09 Security & Privacy\nRisk Tiers, TCC/Sandbox, Threat Model"]
    AI & VOICE & VIS & CTRL & AUTO & MEM & PLUG & SEC --> SYS["10 System Architecture\n16 Subsystems & Request Lifecycles"]

    SYS --> STACK["11 Technology Stack\nFrontend, Backend/AI, Data/Web (UNDECIDED)"]
    SYS --> INFRA["12 Local Infrastructure\nOllama/HF Inventory, Benchmarks, 16GB RAM"]
    SYS --> UX["13 UI / UX\nModes, Action Previews, Accessibility"]

    SYS & INFRA & SEC --> QA["15 Testing & Quality\nStrategy, Verification, Observability"]
    GOV & STACK & QA --> ROAD["16 Development Roadmap\nProposed 28-Phase Plan"]
    SYS & INFRA --> OPS["17 Deployment & Maintenance\nPackaging, Cache, Migrations"]
    INFRA & STACK --> RES["18 Research & Glossary\nTrade-offs & Shared Terms"]
```

---

## 3. Domain Cross-Link Verification Rules

1. **Product ↔ Features:** Every capability in [PRODUCT_VISION.md](../01_Product_Foundation/PRODUCT_VISION.md) and [LEGACY_MAXX_AND_V1_CONTEXT.md](../01_Product_Foundation/LEGACY_MAXX_AND_V1_CONTEXT.md) maps to one of the 15 specs in [COMPLETE_FEATURE_CATALOG.md](../02_Feature_Documentation/COMPLETE_FEATURE_CATALOG.md).
2. **Features ↔ Subsystems:** Every feature spec links directly to its underlying subsystem architecture (`03`–`09`, `14`).
3. **Models ↔ Features & Resource Budget:** Every model in [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) and [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) traces to the features that use it and the memory rules in [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md).
4. **Security Everywhere:** [SECURITY_ARCHITECTURE.md](../09_Security_and_Privacy/SECURITY_ARCHITECTURE.md) connects to every data-reading or state-mutating subsystem.
5. **Governance & Open Questions:** Every `UNDECIDED` choice in [TECHNOLOGY_STACK_EVALUATION.md](../11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md) and subsystem docs traces to an ID in [DECISION_LOG.md](../19_Decisions_and_Planning/DECISION_LOG.md) and [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md).

---

## 4. Related Documentation

- [MASTER_INDEX.md](../MASTER_INDEX.md) — Complete file-by-file directory of all 97 documents.
- [PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md](../12_Local_Infrastructure/PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md) — Phase 3 pre-implementation validation sprint (`OQ-11` / `OQ-12`).
- [PHASE3_VOICE_GATE_REVIEW.md](../12_Local_Infrastructure/PHASE3_VOICE_GATE_REVIEW.md) — Phase 3 Voice owner selections (`DEC-026`), license verification, and gate readiness (`OQ-11` / `OQ-12`).
- [PHASE3_VOICE_BENCHMARK_REPORT.md](../12_Local_Infrastructure/PHASE3_VOICE_BENCHMARK_REPORT.md) — Empirical Apple M5 offline STT & TTS benchmarks (`OQ-11` / `OQ-12`).
- [PHASE3_VOICE_SPIKE_REPORT.md](../12_Local_Infrastructure/PHASE3_VOICE_SPIKE_REPORT.md) — Phase 3 Voice dependency, SHA-256 cache integrity, license, and compatibility spike (`OQ-11` / `OQ-12`).
- [FINAL_INITIALIZATION_BLUEPRINT.md](../FINAL_INITIALIZATION_BLUEPRINT.md) — Implementation-ready greenfield blueprint & PEP security.
- [INITIALIZATION_SEQUENCE.md](../INITIALIZATION_SEQUENCE.md) — Startup, DB/IPC bootstrap, & shutdown order.
- [INITIALIZATION_ACCEPTANCE_CRITERIA.md](../INITIALIZATION_ACCEPTANCE_CRITERIA.md) — Phase 1 unit, integration, security & macOS tests.
- [INITIALIZATION_READINESS_CHECKLIST.md](../INITIALIZATION_READINESS_CHECKLIST.md) — Pre-code readiness gate checklist.
- [APPLE_M5_BENCHMARK_REPORT.md](../12_Local_Infrastructure/APPLE_M5_BENCHMARK_REPORT.md) — Empirical Apple M5 benchmark findings & limitations.
- [OQ10_TOOL_CALLING_BENCHMARK_REPORT.md](../12_Local_Infrastructure/OQ10_TOOL_CALLING_BENCHMARK_REPORT.md) — 32-case tool-calling accuracy benchmark.
- [MASTER_PLAN.md](../MASTER_PLAN.md) — Consolidated authoritative master plan.
- [OWNER_ARCHITECTURE_REVIEW.md](../OWNER_ARCHITECTURE_REVIEW.md) — Phase 28 Gate architecture review & owner checklist.
- [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md) — Concise 5-group owner decision packet.
- [SYSTEM_ARCHITECTURE.md](./SYSTEM_ARCHITECTURE.md) — Technical architecture diagram of the 16 subsystems.
- [AGENTS.md](../AGENTS.md) — How AI coding agents navigate and maintain this knowledge graph.
