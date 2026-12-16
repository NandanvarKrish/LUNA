# COMPLETE FEATURE CATALOG

> **Decision Status:** `CONFIRMED` (Scope Preservation Across All 15 Domains) | `PROPOSED` / `UNDECIDED` (Implementation Timing & Exact Tech Choices)

---

## 1. Overview

This catalog indexes all **15 core feature domains** of LUNA, preserving every historical and newly planned capability. Each feature has a full 24-section standalone specification in `02_Feature_Documentation/` detailing user flows, voice/text/visual interaction, internal mechanics, local AI model candidates, permissions, failure modes, and verification criteria.

---

## 2. Master Feature Inventory

| # | Feature Domain | Specification Document | Primary Subsystems | Core Local AI / Asset Dependency | Offline Capable? | Status |
|---|---|---|---|---|---|---|
| **4.1** | **AI Assistant & Intelligence** | [FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md) | AI Intelligence, LUNA Core, Model Runtime | `qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b` | **Yes (100%)** | `CONFIRMED` Core / `PROPOSED` Spec |
| **4.2** | **Voice Activation & Control** | [FEATURE_VOICE_ACTIVATION_AND_CONTROL.md](./FEATURE_VOICE_ACTIVATION_AND_CONTROL.md) | Voice Engine, Desktop UI, Security | `Parakeet TDT`, `Faster-Whisper`, `OmniVoice`, `Silero VAD`, `openWakeWord`, `DeepFilterNet` | **Yes (100%)** | `CONFIRMED` Direction / `UNDECIDED` Tech |
| **4.3** | **Computer Control** | [FEATURE_COMPUTER_CONTROL.md](./FEATURE_COMPUTER_CONTROL.md) | Computer Control Engine, Security | `qwen3.5:9b` / `qwen3-vl:4b` (for visual fallback) | **Yes (100%)** | `PROPOSED` |
| **4.4** | **Automation Engine** | [FEATURE_AUTOMATION_ENGINE.md](./FEATURE_AUTOMATION_ENGINE.md) | Automation Engine, Security, Storage | `qwen3.5:9b` / `qwen2.5-coder:7b` | **Yes (100%)** | `PROPOSED` |
| **4.5** | **File Utilities** | [FEATURE_FILE_UTILITIES.md](./FEATURE_FILE_UTILITIES.md) | File Management Engine, Knowledge Retrieval | `qwen3.5:9b` / `glm-ocr:latest` (scanned PDFs) | **Yes (100%)** | `PROPOSED` |
| **4.6** | **Screen Tools & Visual Intelligence** | [FEATURE_SCREEN_TOOLS_AND_VISION.md](./FEATURE_SCREEN_TOOLS_AND_VISION.md) | Vision Engine, Security, Computer Control | `qwen3-vl:4b`, `glm-ocr:latest` | **Yes (100%)** | `PROPOSED` |
| **4.7** | **Internet Tools** | [FEATURE_INTERNET_TOOLS.md](./FEATURE_INTERNET_TOOLS.md) | Browser & Internet Engine, Security | `qwen3.5:9b` / `qwen3:8b` (local summarization) | **Optional Online** | `CONFIRMED` Optional |
| **4.8** | **System Monitoring & Management** | [FEATURE_SYSTEM_MONITORING.md](./FEATURE_SYSTEM_MONITORING.md) | System Monitoring Engine, Resource Manager | None mandatory (local LLM for insights) | **Yes (100%)** | `PROPOSED` |
| **4.9** | **Security & Privacy** | [FEATURE_SECURITY_AND_PRIVACY.md](./FEATURE_SECURITY_AND_PRIVACY.md) | Security & Permission Engine, Local Storage | None mandatory (deterministic policy engine) | **Yes (100%)** | `CONFIRMED` Core / `PROPOSED` Spec |
| **4.10** | **Package Management** | [FEATURE_PACKAGE_MANAGEMENT.md](./FEATURE_PACKAGE_MANAGEMENT.md) | Computer Control / Package Adapter, Security | `qwen2.5-coder:7b` / `qwen3:8b` (explain/preview) | Partial (discovery offline; install online) | `PROPOSED` |
| **4.11** | **Gaming Hub** | [FEATURE_GAMING_HUB.md](./FEATURE_GAMING_HUB.md) | Integrations, System Monitoring, Desktop UI | Optional local LLM | **Yes** (launcher-dependent) | `PROPOSED` / `FUTURE` |
| **4.12** | **Media Control** | [FEATURE_MEDIA_CONTROL.md](./FEATURE_MEDIA_CONTROL.md) | Computer Control / Media Adapter, Voice | None mandatory (`qwen3:8b` for intent) | **Yes (100%)** | `PROPOSED` |
| **4.13** | **Productivity** | [FEATURE_PRODUCTIVITY.md](./FEATURE_PRODUCTIVITY.md) | Memory, Automation, Local Storage | `qwen3.5:9b` / `qwen3:8b` | **Yes** (local-first; external sync optional) | `PROPOSED` |
| **4.14** | **Memory & Knowledge** | [FEATURE_MEMORY_AND_KNOWLEDGE.md](./FEATURE_MEMORY_AND_KNOWLEDGE.md) | Memory Engine, Knowledge Retrieval, Storage | Local embedding model + `qwen3.5:9b` | **Yes (100%)** | `PROPOSED` |
| **4.15** | **Plugin & Extension System** | [FEATURE_PLUGIN_AND_EXTENSION_SYSTEM.md](./FEATURE_PLUGIN_AND_EXTENSION_SYSTEM.md) | Plugin & Tool Engine, Security | Any via Core tool registry | **Yes** (plugin-dependent) | `PROPOSED` / `FUTURE` |

---

## 3. Cross-Feature Dependency Principles

1. **Every Action-Taking Feature Routes Through Security:** Features 4.3, 4.4, 4.5, 4.6, 4.7, 4.10, 4.11, 4.12, and 4.15 must obtain capability clearance from Feature 4.9 (`Security & Privacy`) before mutating state or accessing sensitive data.
2. **Voice & Text Share One Core:** Feature 4.2 (`Voice Activation & Control`) and the text UI both feed normalized intent payloads into Feature 4.1 (`AI Assistant & Intelligence`).
3. **Model Budget Sharing:** Features 4.1, 4.2, 4.5, 4.6, and 4.14 share the 16 GB unified memory pool coordinated by [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md).

---

## 4. Related Documentation

- [FEATURE_PRIORITIZATION.md](./FEATURE_PRIORITIZATION.md) — Tiering, sequencing, and MVP cutline recommendations.
- [PRODUCT_VISION.md](../01_Product_Foundation/PRODUCT_VISION.md) — Product goals these features serve.
- [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) — Subsystem architecture realizing these 15 domains.
- [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](../10_System_Architecture/KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md) — Visual map connecting features to subsystems.
