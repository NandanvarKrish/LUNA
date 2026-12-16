# AI ARCHITECTURE

> **Decision Status:** `CONFIRMED` (Local-First Core, No Mandatory Cloud, Truthful Verification) | `PROPOSED` (Cognitive Loop & Routing Design) | `UNDECIDED` (Runtime & Final Model Assignments)

---

## 1. Subsystem Overview

The **AI Intelligence Engine** is the reasoning and orchestration brain of LUNA. Unlike a stateless chatbot UI, it operates as a structured **Context → Route → Plan → Gate → Execute → Verify → Respond** loop running strictly over local language, coding, vision, and OCR models.

---

## 2. Conceptual Pipeline (Mermaid)

```mermaid
flowchart TD
    IN["Normalized User Input (Voice Transcript / Text)"] --> CTX["Context & Memory Assembler\n(Session + Long-Term + RAG + Active App)"]
    CTX --> TRIAGE["Intent & Complexity Triage\n(Deterministic Fast-Path vs Local LLM)"]
    TRIAGE -->|Deterministic Simple Action| TOOL_PROP["Typed Tool Call Proposal"]
    TRIAGE -->|Reasoning / Multi-Step / Coding / Vision| ROUTER["Model Router\n(16 GB RAM & Capability Aware)"]
    ROUTER --> LLM["Local Model Runtime\n(qwen3.5:9b / qwen3:8b / qwen2.5-coder:7b / qwen3-vl:4b / glm-ocr)"]
    LLM -->|Direct Answer| VERIFY_TEXT["Truthfulness & Citation Gate"]
    LLM -->|Tool Call(s)| TOOL_PROP
    TOOL_PROP --> SEC["Security & Permission Engine\n(Policy Check / User Approval)"]
    SEC -->|Denied / Blocked| RECOVER["Honest Refusal / Alternative"]
    SEC -->|Approved| EXEC["LUNA Core Tool Dispatcher"]
    EXEC --> POST["Post-Action Verifier\n(Inspect Actual OS/File/App State)"]
    POST -->|Verified or Failed Observation| LLM
    VERIFY_TEXT --> OUT["Streaming Text / TTS-Ready Response"]
    RECOVER --> OUT
```

---

## 3. Core Responsibilities

1. **Intent Recognition & Fast-Path Triage:** Separate deterministic commands (e.g., *"Pause music"*, *"Mute mic"*) from open-ended reasoning, coding, file analysis, or multi-step planning to avoid unnecessary LLM latency.
2. **Context Budgeting:** Assemble system instructions, safety boundaries, active window metadata, short-term turns, and retrieved RAG chunks within a bounded token window (e.g., 4k–8k tokens) tailored to local 4B–9B models.
3. **Model Routing:** Select the optimal single model for the task while respecting the 1–2 concurrent model cap on 16 GB unified memory. See [MODEL_ROUTING_AND_ORCHESTRATION.md](./MODEL_ROUTING_AND_ORCHESTRATION.md).
4. **Task Decomposition & Tool Calling:** Break compound requests into explicit steps with schema-validated tool arguments. See [AGENT_EXECUTION_AND_TOOL_CALLING.md](./AGENT_EXECUTION_AND_TOOL_CALLING.md).
5. **Post-Action Verification & Truthfulness (`CONFIRMED`):** Never infer success from issuing a tool call; inspect actual returned state and forbid fabricated claims.
6. **Conversation Management:** Maintain session threads, rolling summaries for long chats, barge-in cancellation, and Incognito mode isolation. See [PERSONALITY_AND_CONVERSATION_DESIGN.md](./PERSONALITY_AND_CONVERSATION_DESIGN.md).

---

## 4. Architectural Boundaries

- **Owns:** Prompt templates, context budgeting, routing policy, plan state machine, tool-call schema validation, response formatting.
- **Does NOT Own:** Direct OS/file/network execution (delegated to LUNA Core drivers), permission policy enforcement (owned by Security & Permission Engine), model weight loading internals (owned by Model Runtime Layer), or persistent storage tables (owned by Memory & Storage).

---

## 5. Related Documentation

- [FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md](../02_Feature_Documentation/FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md) — Complete 24-section feature specification.
- [MODEL_ROUTING_AND_ORCHESTRATION.md](./MODEL_ROUTING_AND_ORCHESTRATION.md) — How local models are selected and swapped.
- [AGENT_EXECUTION_AND_TOOL_CALLING.md](./AGENT_EXECUTION_AND_TOOL_CALLING.md) — Tool schemas, loops, retries, and verification.
- [PERSONALITY_AND_CONVERSATION_DESIGN.md](./PERSONALITY_AND_CONVERSATION_DESIGN.md) — Conversational voice/text behavior and honesty rules.
- [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) — Verified local Ollama inventory.
- [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) — Integration into the 16-subsystem architecture.
