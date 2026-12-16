# PROJECT CONTEXT: LUNA

> **Decision Status:** `CONFIRMED` (Core Project Brief & Hardware/Asset Inventory) | `UNDECIDED` (Product Identity, Tech Stack, Final Model Assignments)  
> **Last Inspected:** 2026-12-17  
> **Workspace Path:** `/Users/krishnandanvar/Documents/LUNA`

---

## 1. Executive Summary

**LUNA** (formerly known as **MAXX**) is an in-planning, startup-grade, **local-first, voice-first AI desktop system**. Rather than acting as a passive text chatbot wrapper around a remote LLM, LUNA is designed to understand natural-language intent, reason across multi-step plans, inspect screen and file context, invoke authorized local tools, control desktop applications safely, and verify execution outcomes before reporting back to the user.

This document provides complete standalone context so any engineer, architect, or AI coding agent can understand the entire project without access to prior conversations.

---

## 2. Current Repository & Workspace Reality (`VERIFIED`)

A direct inspection of `/Users/krishnandanvar/Documents/LUNA` on 2026-12-17 established the following facts:

- **Git State:** Single commit `7663362` (`Initial commit`, 2026-12-17) on branch `main` tracking `origin/main`.
- **Workspace Contents:** Only `LICENSE` (MIT License, Copyright (c) 2026 Krish Nandanvar) and a 1-line `README.md` (`# LUNA`).
- **Implementation Status:** **Zero LUNA source code, UI, backend services, tests, or configuration files exist in this repository.** The project is in a clean planning-before-implementation phase.
- **Legacy Source Absence:** Earlier iterations (former name **MAXX**, and a legacy LUNA v1 prototype exploring React, TypeScript, Vite, Tauri, Python, JSON storage, and Gemini API integration) are **not present** inside `/Users/krishnandanvar/Documents/LUNA`. Historical context for those versions is documented from the owner's project brief in [LEGACY_MAXX_AND_V1_CONTEXT.md](./01_Product_Foundation/LEGACY_MAXX_AND_V1_CONTEXT.md) and must never be confused with the rebuilt local-first architecture.

---

## 3. Project Identity & Strategic Direction

### 3.1 Confirmed Core Decisions (`CONFIRMED`)

- **Application Form:** Desktop application.
- **Local-First Core AI:** Core intelligence, reasoning, vision, voice, and memory must execute locally on the user's machine.
- **No Mandatory Cloud AI:** Cloud APIs (including Gemini or remote LLM endpoints) must **not** be required for LUNA to operate.
- **Offline Capability:** LUNA must work locally and support offline execution wherever technically possible.
- **Optional Internet Tools:** Internet access may be used optionally for web search, browsing, webpage summarization, and authorized downloads.
- **Voice-First + Multimodal:** Voice is a primary interaction modality, paired with full text and visual UI support.
- **Architecture Before Code:** Complete product, architecture, and stack planning must precede implementation.
- **Asset Reuse & Benchmarking:** Evaluate and benchmark existing local models and voice assets before downloading new or duplicate models.
- **Honest Verification:** LUNA must never fabricate task completion; it must verify outcomes and communicate errors, partial results, and limitations transparently.

### 3.2 Unresolved Product Identity (`UNDECIDED`)

Three candidate product identities are under evaluation by the project owner (documented in detail in [PRODUCT_IDENTITY.md](./01_Product_Foundation/PRODUCT_IDENTITY.md)):

1. **AI Assistant** — A focused voice-first desktop assistant layered on top of existing OS workflows.
2. **AI Operating Layer** — *(Initial recommendation as a starting point, `PROPOSED`)* A unified intent, automation, memory, and permission layer mediating across apps, files, voice, and OS controls.
3. **AI-Native Computing Environment** — *(Long-term directional possibility, `FUTURE` / `UNDECIDED`)* A deeper workspace paradigm where tasks, interfaces, and workflows are natively organized around AI intent.

The owner has **not** finalized this choice. Documentation preserves all three options and their trade-offs objectively.

---

## 4. Development Machine & Verified Local Assets (`VERIFIED` / `CONFIRMED`)

### 4.1 Development Hardware (Not Necessarily Minimum User Spec)

Direct inspection of the owner's development environment confirmed:

| Attribute | Verified Value | Notes |
|---|---|---|
| **Machine / SoC** | Apple Silicon **Apple M5** (`arm64`) | 10 CPU cores (`hw.ncpu = 10`) |
| **Unified Memory** | **16 GB** (`17,179,869,184` bytes) | Shared between CPU, GPU/Metal, Neural Engine, and macOS |
| **Storage** | **512 GB SSD** (`460 Gi` APFS container, `236 Gi` available) | Shared across OS, user files, Ollama blobs, HF cache |
| **Operating System** | **macOS 27.0.1** (Build `26A434`) | Primary development & benchmarking platform |

Because unified memory is capped at 16 GB, **memory budgeting is a first-order architectural constraint**. The owner prefers avoiding unnecessary concurrent model loading and generally limiting simultaneously resident models to **one or two** where practical. See [RESOURCE_MANAGEMENT.md](./12_Local_Infrastructure/RESOURCE_MANAGEMENT.md).

### 4.2 Local Ollama Model Inventory (`VERIFIED` on Machine; Assignments `PROPOSED`)

Inspection via `ollama list` confirmed five local models currently installed:

| Model | Size | Candidate Purpose (`PROPOSED`) |
|---|---:|---|
| `qwen3.5:9b` | 7.6 GB | Primary general intelligence & reasoning |
| `qwen3:8b` | 5.2 GB | General-purpose / lighter reasoning alternative |
| `qwen2.5-coder:7b` | 4.7 GB | Coding, scripting, and technical automation |
| `qwen3-vl:4b` | 3.3 GB | Screen understanding & visual question answering |
| `glm-ocr:latest` | 2.7 GB | OCR and structured text extraction from images |

> **Important Note (`VERIFIED`):** `ollama list` also shows seven `:cloud` tags (`qwen3.5:397b-cloud`, `kimi-k2.7-code:cloud`, `deepseek-v4-flash:cloud`, `deepseek-v4-flash:0731-cloud`, `gpt-oss:120b-cloud`, `nemotron-3-ultra:cloud`, `kimi-k3:cloud`). Because `:cloud` tags execute remotely rather than locally, they **cannot** be used for LUNA's core local-first workflows. See [LOCAL_AI_MODELS.md](./12_Local_Infrastructure/LOCAL_AI_MODELS.md).

### 4.3 Local Hugging Face Voice Cache (`VERIFIED` on Disk; Runtime `UNVERIFIED`)

Inspection of `~/.cache/huggingface/hub/` confirmed five model caches (several containing `voicestudio-revision` markers from the owner's local **VoiceStudio** tests):

| Cache Directory | Disk Usage | Snapshot Status (`VERIFIED`) | Candidate Role (`PROPOSED`) |
|---|---:|---|---|
| `models--k2-fsa--OmniVoice` | 3.1 GB | Snapshot `c5fdb5cc...` contains `model.safetensors` (2.3 GB), `audio_tokenizer/` (~805 MB), `tokenizer.json` (11 MB), `config.json`; leftover `.incomplete` file in `blobs/` | Local TTS / voice synthesis (~7 GB peak RAM reported in VoiceStudio) |
| `models--deepdml--faster-whisper-large-v3-turbo-ct2` | 1.5 GB | Snapshot `4df90f75...` contains `model.bin` (1.62 GB), `config.json`, `tokenizer.json`, `vocabulary.json`; leftover `.incomplete` file in `blobs/` | High-accuracy local STT |
| `models--csukuangfj--sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8` | 660 MB | Snapshot `2bda32ec...` contains `encoder.int8.onnx` (652 MB), `decoder.int8.onnx`, `joiner.int8.onnx`, `tokens.txt`; leftover `.incomplete` file in `blobs/` | Fast INT8 ONNX local STT |
| `models--csukuangfj--sherpa-onnx-whisper-tiny` | 285 MB | Snapshot `65176e2d...` contains full & int8 encoder/decoder ONNX models and `tiny-tokens.txt`; leftover `.incomplete` files in `blobs/` | Ultra-low-latency / lightweight STT |
| `models--Systran--faster-whisper-base` | 141 MB | Complete snapshot `ebe41f70...` with `model.bin` (145 MB), `config.json`, `tokenizer.json`, `vocabulary.txt` | Balanced lightweight STT |

**Warning:** Presence on disk does not guarantee runtime compatibility, clean checksum integrity (especially where `.incomplete` temp blobs remain), or usable API exposure from VoiceStudio. Every asset must be verified before commitment. See [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](./04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md).

---

## 5. Feature Domains & Conceptual Subsystems

LUNA encompasses **15 feature domains** (Section 4 of the master specification) supported by **16 conceptual subsystems** (Section 7):

- **Core Intelligence & Interaction:** AI Assistant & Intelligence, Voice Activation & Control, Screen Tools & Visual Intelligence, Memory & Knowledge, Productivity.
- **Action & Control:** Computer Control, Automation Engine, File Utilities, Internet Tools, Media Control, Package Management, Gaming Hub.
- **Trust, Health & Extensibility:** Security & Privacy, System Monitoring & Management, Plugin & Extension System.

Every technology stack candidate (Tauri 2, React/TS/Vite, Rust, Python/FastAPI, Ollama/llama.cpp/MLX, SQLite/FTS5/`sqlite-vec`, Playwright, platform accessibility APIs) remains **`UNDECIDED`** pending formal evaluation and owner sign-off.

---

## 6. Related Documentation

- [README.md](./README.md) — Documentation hub entry point and reading tracks.
- [MASTER_INDEX.md](./MASTER_INDEX.md) — Complete navigable index of every document in LUNA AI Brain.
- [AGENTS.md](./AGENTS.md) — Mandatory operating rules for AI coding agents.
- [PRODUCT_VISION.md](./01_Product_Foundation/PRODUCT_VISION.md) — Long-term strategic vision and value proposition.
- [PRODUCT_IDENTITY.md](./01_Product_Foundation/PRODUCT_IDENTITY.md) — Detailed trade-offs between AI Assistant, AI Operating Layer, and AI-Native Computing Environment.
- [SYSTEM_ARCHITECTURE.md](./10_System_Architecture/SYSTEM_ARCHITECTURE.md) — Conceptual 16-subsystem architecture and boundaries.
- [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) — Formal record of confirmed, proposed, undecided, and legacy items.
- [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Decisions required from the owner before implementation.
