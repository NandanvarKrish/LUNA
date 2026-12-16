# SYSTEM ARCHITECTURE

> **Decision Status:** `PROPOSED` (16-Subsystem Conceptual Architecture) | `CONFIRMED` (Local-First, Modular, Permission-Gated Principles) | `UNDECIDED` (Implementation Stack & IPC Transport, `OQ-05`–`OQ-09`)

---

## 1. Architectural Overview

LUNA is structured into **16 modular conceptual subsystems** organized into four clear layers:
1. **Interaction Layer:** Desktop Interface, Voice Engine, Vision Engine.
2. **Core Orchestration & Cognition:** LUNA Core, AI Intelligence Engine, Model Runtime Layer, Security and Permission Engine.
3. **State, Knowledge & Automation:** Memory Engine, Knowledge Retrieval Engine, Automation Engine, System Monitoring Engine, Local Storage Infrastructure.
4. **Action & Extension Layer:** Computer Control Engine, File Management Engine, Browser and Internet Engine, Plugin and Tool Engine.

No technology stack is silently locked in by this architecture; every subsystem interacts via typed internal contracts.

---

## 2. Master Conceptual Architecture Diagram (Mermaid)

```mermaid
flowchart TB
    subgraph Interaction["Interaction & Perception Layer"]
        UI["1. Desktop Interface\n(Chat, Voice Pill, Approvals, Dashboard)"]
        VOICE["5. Voice Engine\n(Wake-Word, VAD, STT, TTS, Barge-In)"]
        VIS["6. Vision Engine\n(Capture, OCR, VQA, Privacy Guard)"]
    end

    subgraph Core["Orchestration, Intelligence & Trust"]
        CORE["2. LUNA Core\n(Event Bus, Session/Task Coordinator, Tool Dispatcher)"]
        AI["3. AI Intelligence Engine\n(NLU, Router, Planner, Verifier)"]
        RUNTIME["4. Model Runtime Layer\n(Ollama / llama.cpp / MLX, 1-2 Model Cap)"]
        SEC["14. Security & Permission Engine\n(Risk Tiers, Policy Gate, Audit Broker)"]
    end

    subgraph State["Memory, Knowledge, Automation & Telemetry"]
        MEM["7. Memory Engine\n(Working, Session, Long-Term)"]
        RAG["8. Knowledge Retrieval Engine\n(Chunker, FTS5, Vector Hybrid Search)"]
        AUTO["10. Automation Engine\n(Schedules, File/OS Triggers, DAG Runner)"]
        MON["13. System Monitoring Engine\n(CPU, 16GB RAM Guard, Battery, Procs)"]
        DB["16. Local Storage Infrastructure\n(SQLite + FTS5 + Vector + OS Keychain)"]
    end

    subgraph Action["Execution & Extension Layer"]
        CTRL["9. Computer Control Engine\n(Native OS, AX Tree, Media, Apps)"]
        FILES["11. File Management Engine\n(Safe Ops, Trash, PDF/DOCX, Dedupe)"]
        WEB["12. Browser & Internet Engine\n(Optional Web Search, Fetch, Playwright)"]
        PLUG["15. Plugin & Tool Engine\n(Manifests, Sandboxed Subprocesses)"]
    end

    UI <--> CORE
    VOICE <--> CORE
    VIS <--> CORE
    CORE <--> AI
    AI <--> RUNTIME
    MON -->|Resource Pressure| RUNTIME
    MON -->|Throttle Signals| AUTO
    CORE <--> MEM
    MEM <--> RAG
    MEM <--> DB
    RAG <--> DB
    AUTO <--> CORE
    CORE --> SEC
    SEC -->|Authorized Calls Only| CTRL
    SEC -->|Authorized Calls Only| FILES
    SEC -->|Authorized Calls Only| WEB
    SEC -->|Authorized Calls Only| PLUG
    SEC -->|Authorized Screen/Doc| VIS
    SEC --> DB
    MON --> CORE
```

---

## 3. Core Architectural Invariants

1. **Single Trusted Hub (`LUNA Core` + `Security Engine`):** The Desktop UI and Plugins never call OS control, filesystem mutation, or raw SQLite writes directly; all actions pass through Core and Security.
2. **Resource-Governed Model Loading:** `System Monitoring Engine` and `Model Runtime Layer` coordinate continuously so heavy models (`qwen3.5:9b`, `OmniVoice`, `qwen3-vl:4b`) never silently exhaust 16 GB unified memory.
3. **Optional Network Boundary:** `Browser & Internet Engine` is strictly isolated behind an Offline Lock policy; disconnecting the network disables online tools cleanly without affecting any of the other 15 subsystems.
4. **Honest Error Propagation:** Every subsystem returns structured `Outcome { status: verified | partial | failed | unverified | blocked, evidence, error }` objects—never swallowing silent failures.

---

## 4. Related Documentation

- [SUBSYSTEM_RESPONSIBILITIES_AND_INTERFACES.md](./SUBSYSTEM_RESPONSIBILITIES_AND_INTERFACES.md) — Detailed boundary & contract specs for all 16 subsystems.
- [END_TO_END_REQUEST_LIFECYCLES.md](./END_TO_END_REQUEST_LIFECYCLES.md) — Sequence diagrams for text, voice, vision, automation, and memory lifecycles.
- [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](./KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md) — Complete interconnected documentation map.
- [TECHNOLOGY_STACK_EVALUATION.md](../11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md) — Candidate technologies mapped onto these 16 subsystems.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — Memory and CPU budgeting across subsystems.
