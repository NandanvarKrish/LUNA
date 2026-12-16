# OPEN QUESTIONS

> **Status:** `UNDECIDED` Register  
> **Purpose:** Tracks every unresolved product, architectural, model, UX, security, and roadmap decision that requires explicit **project owner input** before implementation begins.

---

## 1. Product & Scope Questions (Critical Path)

| ID | Question | Options / Context | Impacted Docs | Blocking? |
|---|---|---|---|---|
| **OQ-01** | **Which Product Identity is official for v1?** | (A) AI Assistant, (B) AI Operating Layer (`PROPOSED` starting point), or (C) AI-Native Computing Environment (`FUTURE`). | [PRODUCT_IDENTITY.md](../01_Product_Foundation/PRODUCT_IDENTITY.md), [DESKTOP_UX_AND_INTERACTION_MODES.md](../13_UI_UX/DESKTOP_UX_AND_INTERACTION_MODES.md) | **Yes** (shapes UI & MVP scope) |
| **OQ-02** | **Which target user persona and OS platform come first?** | macOS-first (matches Apple M5 dev machine) vs simultaneous macOS/Windows/Linux MVP; primary persona (Power User vs Developer vs Voice-First Multitasker). | [TARGET_USERS_AND_USE_CASES.md](../01_Product_Foundation/TARGET_USERS_AND_USE_CASES.md), [OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](../06_Computer_Control/OS_INTEGRATION_MACOS_WINDOWS_LINUX.md) | **Yes** |
| **OQ-03** | **What is the strict MVP feature cutline?** | Which of the 15 features belong in Phase 1 MVP vs v1.1 vs `FUTURE` (e.g., Gaming Hub, Plugin SDK, full Browser Automation)? | [FEATURE_PRIORITIZATION.md](../02_Feature_Documentation/FEATURE_PRIORITIZATION.md) | **Yes** |
| **OQ-04** | **Are legacy MAXX / LUNA v1 assets archived elsewhere?** | Workspace `/Users/krishnandanvar/Documents/LUNA` has no v1 source; should any legacy code or UX specs be referenced or fully discarded? | [LEGACY_MAXX_AND_V1_CONTEXT.md](../01_Product_Foundation/LEGACY_MAXX_AND_V1_CONTEXT.md) | Medium |

---

## 2. Technology Stack & Architecture Questions

| ID | Question | Options / Context | Impacted Docs | Blocking? |
|---|---|---|---|---|
| **OQ-05** | **Which Desktop Shell & UI Stack is approved?** | Tauri 2 + React + TS + Vite + Tailwind + Zustand + Framer Motion + Lucide (`PROPOSED` candidate) vs Electron vs native SwiftUI. | [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](../11_Technology_Stack/FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) | **Yes** |
| **OQ-06** | **What is the Core Backend Architecture?** | Rust (Tauri host) + Python/FastAPI sidecar (`PROPOSED` candidate) vs pure Rust vs decoupled local daemon. | [BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md](../11_Technology_Stack/BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md) | **Yes** |
| **OQ-07** | **Which Local AI Model Runtime(s) will LUNA standardize on?** | Ollama vs `llama.cpp` vs Apple `MLX` vs unified Runtime Abstraction Layer supporting multiple backends. | [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md), [AI_ARCHITECTURE.md](../03_AI_Intelligence/AI_ARCHITECTURE.md) | **Yes** |
| **OQ-08** | **Which Local Storage & Vector Retrieval Engine is approved?** | SQLite + FTS5 + `sqlite-vec` (`PROPOSED`) vs LanceDB / DuckDB / Qdrant local. | [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md) | **Yes** |
| **OQ-09** | **Should LUNA adopt the 16-Subsystem Conceptual Architecture?** | Approve boundaries & IPC contracts in [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) or consolidate/split subsystems. | [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) | **Yes** |

---

## 3. Local AI & Voice Infrastructure Questions

| ID | Question | Options / Context | Impacted Docs | Blocking? |
|---|---|---|---|---|
| **OQ-10** | **Which existing Ollama models pass benchmarks for each role?** | Need empirical benchmarks on `qwen3.5:9b` (7.6 GB), `qwen3:8b` (5.2 GB), `qwen2.5-coder:7b` (4.7 GB), `qwen3-vl:4b` (3.3 GB), `glm-ocr:latest` (2.7 GB). | [MODEL_BENCHMARKING_AND_EVALUATION.md](../12_Local_Infrastructure/MODEL_BENCHMARKING_AND_EVALUATION.md) | **Yes** (before routing lock-in) |
| **OQ-11** | **How should VoiceStudio / OmniVoice be integrated?** | Does VoiceStudio expose a local HTTP/IPC API, or should LUNA load `k2-fsa/OmniVoice` directly? Is ~7 GB peak TTS RAM acceptable alongside a 5–7.6 GB LLM on 16 GB RAM, or is a lighter fallback TTS needed? | [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md), [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) | **Yes** |
| **OQ-12** | **Which cached STT engine becomes default vs fallback?** | `Parakeet TDT 0.6B v3 INT8` (660 MB) vs `Faster-Whisper Large V3 Turbo` (1.5 GB) vs `Faster-Whisper Base` (141 MB) vs `Whisper Tiny ONNX` (285 MB); also need cleanup/checksum check of `.incomplete` blobs. | [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) | **Yes** |
| **OQ-13** | **What is the approved Voice Activation Policy?** | Wake-word (`openWakeWord`) + Push-to-Talk, PTT-only initially, or opt-in continuous listening? What custom wake phrase ("Hey Luna" / "Luna")? | [VOICE_UX_BARGE_IN_AND_SETTINGS.md](../04_Voice_Intelligence/VOICE_UX_BARGE_IN_AND_SETTINGS.md) | Medium |
| **OQ-14** | **Are Ollama `:cloud` tags strictly disallowed or allowed as opt-in?** | `ollama list` contains 7 `:cloud` tags; confirm strict exclusion from LUNA or optional user-toggled fallback. | [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) | Medium |
| **OQ-15** | **Which local embedding model will power Semantic Memory?** | No dedicated embedding model was observed in `ollama list`; benchmark small local embedding model (e.g., `nomic-embed-text` / `bge-small` ONNX) vs Ollama embed. | [KNOWLEDGE_RETRIEVAL_AND_INDEXING.md](../08_Memory_and_Knowledge/KNOWLEDGE_RETRIEVAL_AND_INDEXING.md) | Medium |

---

## 4. Security, Control, Hardware & Planning Questions

| ID | Question | Options / Context | Impacted Docs | Blocking? |
|---|---|---|---|---|
| **OQ-16** | **What are the minimum supported user hardware specs?** | Is 16 GB RAM (like the M5 dev machine) the minimum target, or must LUNA degrade gracefully to 8 GB RAM machines using smaller quantized models? | [HARDWARE_CONSTRAINTS_AND_SCALING.md](../12_Local_Infrastructure/HARDWARE_CONSTRAINTS_AND_SCALING.md) | Medium |
| **OQ-17** | **What permission confirmation tiers are default vs configurable?** | Always confirm destructive ops, shell commands, package installs, and external network writes; decide if users can grant "session trust" for low-risk file/app actions. | [PERMISSIONS_SANDBOXING_AND_AUDIT.md](../09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md) | Medium |
| **OQ-18** | **Should Screen Capture include automatic PII/app blacklisting?** | E.g., auto-blocking capture of password managers, banking URLs, incognito windows, and `.env` files. | [VISION_ARCHITECTURE.md](../05_Vision_System/VISION_ARCHITECTURE.md), [PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md](../09_Security_and_Privacy/PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md) | Medium |
| **OQ-19** | **How should third-party plugins be isolated in v1?** | Out-of-process IPC/WASM/subprocess sandbox vs deferral of third-party plugins to post-MVP (`FUTURE`). | [PLUGIN_AND_EXTENSION_ARCHITECTURE.md](../14_Integrations_and_Plugins/PLUGIN_AND_EXTENSION_ARCHITECTURE.md) | Low (if deferred) |
| **OQ-20** | **Is the proposed 28-Phase Planning Roadmap approved?** | Approve as-is, merge phases, or accelerate a macOS vertical-slice spike after key decisions. | [DEVELOPMENT_ROADMAP.md](../16_Development_Roadmap/DEVELOPMENT_ROADMAP.md) | **Yes** |

---

## 5. Related Documentation

- [DECISION_LOG.md](./DECISION_LOG.md) — Decisions already confirmed or proposed.
- [ASSUMPTIONS_AND_CONSTRAINTS.md](./ASSUMPTIONS_AND_CONSTRAINTS.md) — Known boundaries within which open questions must be answered.
- [DEVELOPMENT_ROADMAP.md](../16_Development_Roadmap/DEVELOPMENT_ROADMAP.md) — Where each open question maps to a planning phase.
- [AGENTS.md](../AGENTS.md) — Requires agents to check this file before making assumptions.
