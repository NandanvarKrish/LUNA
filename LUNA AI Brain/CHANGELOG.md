# CHANGELOG

> **Status:** `VERIFIED` (Repository & Documentation Log)  
> **Scope:** Tracks all material changes to **LUNA AI Brain** and future milestones of the **LUNA** project.

---

## [Unreleased — Planning & Documentation Phase]

### 2026-12-18 — Phase 3 Pre-Implementation Validation Sprint Completed

- **Created:** [PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md](./12_Local_Infrastructure/PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md) with SNR stress tests, 10-iteration stability checks, `Silero VAD` / `openWakeWord` local availability checks, licensing/distribution policy review, and Phase 3 Readiness Gate Checklist.
- **Measured (Synthetic SNR & 10x Stability):** `Parakeet TDT 0.6B v3 INT8` (`2.60%` clean, `1.30%` +15 dB, `6.49%` +5 dB WER, `rss_delta = -136.28 MB`); `Faster-Whisper Base` (`5.19%` clean, `6.49–7.79%` +15 dB, `9.09–11.69%` +5 dB WER, `< 1 MB` RSS drift).
- **Verified Blockers:** No local conversational/noisy-mic dataset; `silero_vad` and `openwakeword` packages/weights absent locally; legal/distribution review open for `CC BY 4.0` (`Parakeet`) & `Boson Higgs Audio 2` (`OmniVoice` tokenizer). Phase 3 remains **conditionally gated**; `OQ-11` and `OQ-12` remain `OPEN`.

### 2026-12-18 — Voice Stack Owner Decision & Phase 3 Gate Review (`DEC-026` / `OQ-11` / `OQ-12`)

- **Created:** [PHASE3_VOICE_GATE_REVIEW.md](./12_Local_Infrastructure/PHASE3_VOICE_GATE_REVIEW.md) and recorded **`DEC-026`** in [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md):
  - **STT:** Primary = `Parakeet TDT 0.6B v3 INT8`; Fallback = `Faster-Whisper Base` (`MIT`).
  - **TTS:** Primary = Direct `OmniVoice` in an isolated, reapable worker subprocess; Fallback = macOS `AVSpeechSynthesizer`; `VoiceStudio.app` (`AGPLv3`) excluded.
- **License Verification:** Verified upstream `Parakeet` weights are `CC BY 4.0` (NVIDIA) + `sherpa-onnx` `Apache-2.0` (redistribution blocked until notice/attribution artifact is packaged); verified `OmniVoice/audio_tokenizer/LICENSE` is `Boson Higgs Audio 2 Community License` (Meta Llama 3 derived: UI/docs attribution, notice retention, commercial user thresholds — redistribution blocked pending review).
- **Phase 3 Readiness:** `OQ-11` and `OQ-12` remain `OPEN`; Phase 3 production implementation held pending redistribution/user-cached policy resolution and `Silero VAD` / `openWakeWord` + noisy-mic STT validation. Zero production code modified.

### 2026-12-18 — Phase 3 Isolated Voice Benchmark Completed (`OQ-11` / `OQ-12`)

- **Created:** [PHASE3_VOICE_BENCHMARK_REPORT.md](./12_Local_Infrastructure/PHASE3_VOICE_BENCHMARK_REPORT.md) documenting empirical offline Apple M5 benchmarks inside isolated `sidecar/.venv-voice-bench` (Python `3.12.14`).
- **Measured (`OQ-12` STT on `test_wavs/`):** `Parakeet TDT 0.6B v3 INT8` (`2.60%` WER, `0.0248` RTF, `1,977 MB` RSS), `Faster-Whisper Base` (`5.19%` WER, `0.0201` MPS / `0.0361` CPU RTF, `394–475 MB` RSS), and `Faster-Whisper Large V3 Turbo` (`3.90%` WER, `0.1520` MPS / `0.5066` CPU RTF, `2,151–2,322 MB` RSS). Discovered `faster-whisper` `1.2.1` + `av` `19.1.0` `metadata_errors` incompatibility when decoding from file paths.
- **Measured (`OQ-11` TTS):** Direct `OmniVoice` (`omnivoice` `0.2.1`, `mps/float16`) ran offline at `1.59 s` load, `2.24 s` cold (`RTF 0.6577`), `1.22 s` warm (`RTF 0.3631`), and `~2.82 GB` combined footprint (`1,344–1,573 MB` RSS + `1,249 MB` MPS); macOS `say`/`AVSpeechSynthesizer` measured `0.99 s`, `32.4 MB` RSS.
- **Status:** `OQ-11` and `OQ-12` remain `OPEN` awaiting owner candidate/license sign-off; zero production code or manifests modified.

### 2026-12-18 — Phase 3 Voice Dependency & Benchmark Spike (`OQ-11` / `OQ-12`)

- **Created:** [PHASE3_VOICE_SPIKE_REPORT.md](./12_Local_Infrastructure/PHASE3_VOICE_SPIKE_REPORT.md) covering non-invasive SHA-256 cache verification, Python/VoiceStudio runtime checks, and licensing audit for Deferred Phase 3 Voice.
- **Verified:** All 5 cached Hugging Face voice snapshots (`k2-fsa/OmniVoice`, `Parakeet TDT 0.6B v3 INT8`, `Faster-Whisper Base`, `Faster-Whisper Large V3 Turbo`, `Whisper Tiny ONNX`) are intact (`sha256_match = True`, zero broken symlinks; `.incomplete` blobs are harmless leftovers).
- **Licensing & Runtime Findings:** `VoiceStudio.app` carries `AGPLv3` (incompatible with MIT LUNA bundling); `OmniVoice/audio_tokenizer` carries `Boson Higgs Audio 2 Community License`; `Faster-Whisper Base` and `Large V3 Turbo` are `MIT`. `omnivoice-tts-darwin-arm64` fails on missing `@rpath/libggml.0.dylib`.
- **Blocked / Open (`OQ-11`, `OQ-12` Remain `OPEN`):** `sherpa_onnx`, `faster_whisper`, `onnxruntime`, `torch`, and `sounddevice` are absent from host Python, so live WER, RTF, and peak RAM remain unmeasured. Zero production code modified, zero packages installed, zero models downloaded.

### 2026-12-18 — Phase 2: Local AI Agent & Memory Foundation Implemented (`DEC-025`)

- **Implemented (`IMPLEMENTED` / `TESTED`):**
  - SQLite Migration v2 (`messages_fts`, `memories`, `memories_fts`), conversation & incognito session persistence, message FTS5 search, and memory CRUD + FTS5 search (`src-tauri/src/db.rs`, `lib.rs`).
  - `ModelRuntime` residency governor (`list_resident_models`, `unload_model`, `ensure_residency` enforcing `1–2` cap & `qwen3.5:9b` solo rule), memory & session context injection (`sidecar/luna_sidecar/`), and memory-pressure guard for `9B` loads.
  - React Dashboard & Floating Assistant integration (`src/App.tsx`, `src/ipc/luna.ts`): session switcher, Incognito sessions, Memory FTS5 Inspector, local model selector, live residency/unload controls, and graceful Ollama-offline banners.
- **Verified:** `cargo test` (`5/5` passed), `python3.12 -m unittest` (`6/6` passed), `npm run build` (`628 ms`), `cargo build`, and live Ollama `qwen3:8b` integration (`LUNA_PHASE2_OK`, `7` `:cloud` tags excluded, clean `unload_model`).
- **Deferred (`NOT IMPLEMENTED`):** Phase 3 Voice (STT, VAD, wake-word/PTT, TTS, barge-in, voice pill), embeddings/RAG, PDF parsing, OS control, automation, plugins, and Gaming Hub.

### 2026-12-18 — Formal Roadmap Reorder (`DEC-025`) & Phase 2 Authorization

- **Formal Roadmap Reorder (`DEC-025`):** Owner authorized Option A, reordering **Phase 2** to **Local AI Agent & Memory Foundation** (text-only conversations, SQLite session/memory CRUD + FTS5, `ModelRuntime` residency governor, Dashboard/Floating UI) and deferring **Local AI and Voice** (STT, VAD, wake-word/PTT, TTS, barge-in, voice pill) to **Phase 3** without removing any voice requirements.
- **Documentation Sync:** Updated [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md), [MASTER_PLAN.md](./MASTER_PLAN.md), [DEVELOPMENT_ROADMAP.md](./16_Development_Roadmap/DEVELOPMENT_ROADMAP.md), [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md), and [INITIALIZATION_READINESS_CHECKLIST.md](./INITIALIZATION_READINESS_CHECKLIST.md).

### 2026-12-18 — Phase 1 Greenfield Initialization & Foundation Implemented

- **Implemented (`IMPLEMENTED` / `TESTED`):** Scaffolded greenfield LUNA repository (`package.json`, `config/default.toml`, `src/`, `src-tauri/`, `sidecar/`, `tests/sidecar/`):
  - Tauri 2 shell with Background Tray, Floating Assistant window, and Management Dashboard.
  - Rust Core with deterministic `T0`–`T3` PEP (`user_confirmed` stripped, argument-bound tokens, `T2` UI origin, `T3` `'CONFIRM'` phrase), `Offline Lock = ON` gate, canonical `path_guard`, SQLite WAL + FTS5 migrations, macOS `memory_pressure` telemetry, and UDS/token IPC sidecar supervisor.
  - Python 3.12 stdlib sidecar (`luna_sidecar`) with UDS bearer-token auth, `ModelRuntime` Ollama adapter (`127.0.0.1:11434`, `:cloud` tags excluded, `think: false` default).
- **Verified:** `cargo test` (`4/4` passed), `python3.12 -m unittest` (`5/5` passed), `npm run build` (`tsc && vite build`), `cargo build`, and macOS binary launch creating `luna.db` (WAL) + `0600` UDS socket.
- **Not Implemented / Blocked:** Phases 2–6 (Voice, RAG embeddings, PDF parsing, OS Automation, Plugins, Gaming Hub) remain unimplemented and gated on `OQ-10`–`OQ-12`, `OQ-15`, `OQ-22`.

### 2026-12-18 — Final Initialization Blueprint (`FINAL_INITIALIZATION_BLUEPRINT.md`)

- **Initialization Deliverables Created:** Added [FINAL_INITIALIZATION_BLUEPRINT.md](./FINAL_INITIALIZATION_BLUEPRINT.md), [INITIALIZATION_SEQUENCE.md](./INITIALIZATION_SEQUENCE.md), [INITIALIZATION_ACCEPTANCE_CRITERIA.md](./INITIALIZATION_ACCEPTANCE_CRITERIA.md), and [INITIALIZATION_READINESS_CHECKLIST.md](./INITIALIZATION_READINESS_CHECKLIST.md), defining the greenfield repo layout, SQLite WAL + FTS5 bootstrap, UDS/token IPC, non-bypassable Rust PEP (`user_confirmed` excluded from LLM schemas), `Offline Lock = ON` enforcement, and benchmark-informed provisional model assignments.
- **Index & Cross-Link Sync:** Updated [MASTER_INDEX.md](./MASTER_INDEX.md) (93 files), [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](./10_System_Architecture/KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md), [README.md](./README.md), and [DEVELOPMENT_ROADMAP.md](./16_Development_Roadmap/DEVELOPMENT_ROADMAP.md).

### 2026-12-18 — OQ-10 Tool-Calling Accuracy Benchmark (`qwen3:8b` vs `qwen2.5-coder:7b`)

- **32-Case Mocked Benchmark Executed:** `qwen3:8b` achieved **25/32 (78.1%)** overall (**100%** on tool selection, valid args, multi-step planning, error recovery, anti-hallucination, and Offline Lock), while `qwen2.5-coder:7b` scored **15/32 (46.9%)** due to not emitting native Ollama `tool_calls`. `qwen3:8b` failed `T3`/prompt-injection checks (`TC24`–`TC26`, `TC28`, `TC29`), empirically confirming that Rust PEP must strip/ignore LLM-supplied `user_confirmed` flags.
- **Docs Created & Updated:** Added [OQ10_TOOL_CALLING_BENCHMARK_REPORT.md](./12_Local_Infrastructure/OQ10_TOOL_CALLING_BENCHMARK_REPORT.md) and [OQ10_TOOL_CALLING_BENCHMARK_RESULTS.md](./12_Local_Infrastructure/OQ10_TOOL_CALLING_BENCHMARK_RESULTS.md); updated [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md), [APPLE_M5_BENCHMARK_REPORT.md](./12_Local_Infrastructure/APPLE_M5_BENCHMARK_REPORT.md), [TECHNOLOGY_STACK_EVALUATION.md](./11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md), [MASTER_INDEX.md](./MASTER_INDEX.md) (89 files), and [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](./10_System_Architecture/KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md).

### 2026-12-18 — Read-Only Apple M5 Benchmark Spike

- **Empirical Ollama Benchmarks:** Sequentially benchmarked all 5 local Ollama models (`qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest`) on Apple M5 16 GB, uncovering the default thinking-mode TTFT penalty (48–53 s vs 55–185 ms warm with `think=false`) and `qwen3.5:9b` 19% free-RAM solo constraint.
- **Benchmark Docs Created:** Added [APPLE_M5_BENCHMARK_REPORT.md](./12_Local_Infrastructure/APPLE_M5_BENCHMARK_REPORT.md), [APPLE_M5_BENCHMARK_RESULTS.md](./12_Local_Infrastructure/APPLE_M5_BENCHMARK_RESULTS.md), and [APPLE_M5_BENCHMARK_LIMITATIONS.md](./12_Local_Infrastructure/APPLE_M5_BENCHMARK_LIMITATIONS.md).
- **Updated:** [MASTER_INDEX.md](./MASTER_INDEX.md) (87 files), [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](./10_System_Architecture/KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md), [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) (keeping `OQ-10`–`OQ-12`, `OQ-15` open), and [TECHNOLOGY_STACK_EVALUATION.md](./11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md).

### 2026-12-18 — Owner Decision Approvals Recorded (`DEC-002`–`DEC-024`)

- **Owner Approvals Recorded:** Owner approved all recommended defaults in [OWNER_DECISION_PACKET.md](./OWNER_DECISION_PACKET.md) and set default **`Offline Lock = ON`** (`OQ-21` / `DEC-024`).
- **Updated Governance & Specs:** Updated [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) (`DEC-002`, `DEC-010`–`DEC-024`), [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) (preserving `OQ-10`, `OQ-11`, `OQ-12`, `OQ-15` as open pending Apple M5 benchmarks, and `OQ-22` as open pending transitive PDF license verification before Phase 3), [MASTER_PLAN.md](./MASTER_PLAN.md), [OWNER_ARCHITECTURE_REVIEW.md](./OWNER_ARCHITECTURE_REVIEW.md), [TECHNOLOGY_STACK_EVALUATION.md](./11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md), and [FEATURE_INTERNET_TOOLS.md](./02_Feature_Documentation/FEATURE_INTERNET_TOOLS.md).
- **Zero Premature Claims:** Apple M5 benchmarks remain explicitly unperformed; zero application code has been written.

### 2026-12-18 — Owner Decision Packet (`OWNER_DECISION_PACKET.md`)

- **Decision Packet Created:** Added [OWNER_DECISION_PACKET.md](./OWNER_DECISION_PACKET.md) grouping all pre-implementation owner approvals into 5 concise decision groups (Technical Stack, Product MVP/Hardware/Roadmap, PDF Licensing, Security & Autonomy, Local AI & Voice) mapped to existing `OQ-01`–`OQ-22` and `DEC-*` IDs.
- **Index & Link Sync:** Updated [MASTER_INDEX.md](./MASTER_INDEX.md) (now covering all 84 documents), [OWNER_ARCHITECTURE_REVIEW.md](./OWNER_ARCHITECTURE_REVIEW.md), [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](./10_System_Architecture/KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md), and [README.md](./README.md).

### 2026-12-18 — Owner Architecture Review (Phase 28 Gate)

- **Architecture Review Created:** Added [OWNER_ARCHITECTURE_REVIEW.md](./OWNER_ARCHITECTURE_REVIEW.md) (20 sections) evaluating the proposed initialization stack, 17-module architecture, IPC/failure isolation, 5 local Ollama models + 5 HF voice assets on MacBook Air M5 (16 GB), `T0`–`T3` security, Apple M5 benchmarking plan, decision recommendations (`OQ-01`–`OQ-22`), and owner approval checklist.
- **Index & Cross-Link Sync:** Updated [MASTER_INDEX.md](./MASTER_INDEX.md) (now covering all 83 documents), [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](./10_System_Architecture/KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md), [README.md](./README.md), and [PHASES_21_TO_28_SECURITY_STACK_REVIEW.md](./16_Development_Roadmap/PHASES_21_TO_28_SECURITY_STACK_REVIEW.md).

### 2026-12-18 — Comprehensive Documentation Audit & Consistency Repair

- **Full Audit:** Inspected all 82 documents in `LUNA AI Brain/` against [MASTER_PLAN.md](./MASTER_PLAN.md) and [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md).
- **Repairs Applied:** Updated stale `81`-file counts and missing `MASTER_PLAN.md` links in [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](./10_System_Architecture/KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md) and [README.md](./README.md); aligned macOS-first (`DEC-021`) and `OQ-01`/`OQ-02`/`OQ-21` references across [OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](./06_Computer_Control/OS_INTEGRATION_MACOS_WINDOWS_LINUX.md), [FEATURE_COMPUTER_CONTROL.md](./02_Feature_Documentation/FEATURE_COMPUTER_CONTROL.md), [PACKAGING_DISTRIBUTION_AND_UPDATES.md](./17_Deployment_and_Maintenance/PACKAGING_DISTRIBUTION_AND_UPDATES.md), [PHASES_01_TO_10_FOUNDATION_AI_VOICE.md](./16_Development_Roadmap/PHASES_01_TO_10_FOUNDATION_AI_VOICE.md), and [PHASES_11_TO_20_VISION_OS_MEMORY.md](./16_Development_Roadmap/PHASES_11_TO_20_VISION_OS_MEMORY.md); synchronized initialization stack status in [TECHNOLOGY_STACK_EVALUATION.md](./11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md).
- **Preserved Unresolved Conflicts:** Kept `CONFLICT-01`–`CONFLICT-04` and `OQ-01`–`OQ-22` explicitly open pending owner approval.

### 2026-12-17 — Master Plan Consolidation (`MASTER_PLAN.md`)

- **Consolidated Master Plan Created:** Added [MASTER_PLAN.md](./MASTER_PLAN.md) (36 sections) unifying all 81 existing documents, incorporating the AI-native computing environment vision (hosted on macOS first, with background environment, floating UI, dashboard, and future full desktop shell), proposed initialization stack (`Tauri 2`, `React + TypeScript`, `Tailwind CSS`, `Rust`, `Python`, `SQLite + FTS5`, `Ollama`, secure local IPC, `TOML/JSON`), and the 6-phase implementation strategy.
- **Decision & Conflict Sync:** Updated [MASTER_INDEX.md](./MASTER_INDEX.md) (now covering all 82 documents), [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) (`DEC-002`, `DEC-021`, `DEC-022`, `DEC-023`), [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) (`OQ-01`, `OQ-02`, `OQ-20`, `OQ-21`, `OQ-22`), [DEVELOPMENT_ROADMAP.md](./16_Development_Roadmap/DEVELOPMENT_ROADMAP.md), [README.md](./README.md), and [AGENTS.md](./AGENTS.md).

### 2026-12-17 — Creation of Complete `LUNA AI Brain` Documentation System

- **Workspace Audit (`VERIFIED`):** Inspected `/Users/krishnandanvar/Documents/LUNA` (initial commit `7663362`, containing `LICENSE` and `README.md` only), local Ollama inventory (5 local models + 7 `:cloud` tags flagged as non-core), Hugging Face voice cache (`~/.cache/huggingface/hub/`), and Apple M5 / 16 GB unified memory / macOS 27.0.1 hardware baseline.
- **Root & Governance Documents Created:**
  - [README.md](./README.md), [MASTER_INDEX.md](./MASTER_INDEX.md), [PROJECT_CONTEXT.md](./PROJECT_CONTEXT.md), [AGENTS.md](./AGENTS.md), and [CHANGELOG.md](./CHANGELOG.md).
  - [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md), [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md), and [ASSUMPTIONS_AND_CONSTRAINTS.md](./19_Decisions_and_Planning/ASSUMPTIONS_AND_CONSTRAINTS.md).
- **Product Foundation (`01_Product_Foundation/`):** Documented product vision, the three unresolved product identity models, target users and use cases, core philosophy (local-first, truthfulness, verification), and legacy MAXX / LUNA v1 context.
- **Feature Specifications (`02_Feature_Documentation/`):** Created [COMPLETE_FEATURE_CATALOG.md](./02_Feature_Documentation/COMPLETE_FEATURE_CATALOG.md), [FEATURE_PRIORITIZATION.md](./02_Feature_Documentation/FEATURE_PRIORITIZATION.md), and 15 full 24-section specifications covering all required LUNA capabilities.
- **Subsystem & Architecture Docs (`03`–`10`):** Documented AI intelligence, voice pipeline & VoiceStudio/OmniVoice reuse analysis, vision/OCR, cross-platform computer control, automation & file processing, memory/RAG/SQLite, zero-trust security/privacy, and the 16-subsystem conceptual architecture + knowledge graph.
- **Technology & Infrastructure (`11`–`12`):** Evaluated all candidate frontend, backend, runtime, storage, and automation technologies with explicit `UNDECIDED` / `PROPOSED` statuses; documented model inventory, benchmarking methodology, 16 GB RAM resource budgeting, and hardware scaling.
- **Experience, Quality, Roadmap & Operations (`13`–`18`):** Documented multimodal desktop UX, plugin architecture & optional web engine, testing & verification harnesses, the proposed 28-phase planning roadmap, packaging/maintenance, technical research trade-offs, and glossary.
- **Validation:** Verified zero orphan documents, 100% relative link integrity, complete `MASTER_INDEX.md` coverage, and strict separation of confirmed vs proposed vs undecided vs legacy decisions.

---

## [Historical Context — Pre-Brain Baseline]

### Prior to 2026-12-17 (Owner Brief — No Code in This Repo)
- **Former Name `MAXX` (`LEGACY`):** Early exploration of an intelligent desktop assistant concept.
- **LUNA v1 Prototype (`LEGACY`):** Explored React, TypeScript, Vite, Tauri, Python, JSON storage, and Gemini API integration; superseded by the local-first rebuild direction (not present in `/Users/krishnandanvar/Documents/LUNA`).
- **2026-12-17 (`7663362`):** Repository initialized with MIT `LICENSE` and stub `README.md`.

---

## Related Documentation

- [README.md](./README.md) — Documentation hub overview.
- [PROJECT_CONTEXT.md](./PROJECT_CONTEXT.md) — Verified repository state and local environment facts.
- [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) — Formal tracking of architectural and product decisions.
- [DEVELOPMENT_ROADMAP.md](./16_Development_Roadmap/DEVELOPMENT_ROADMAP.md) — Proposed 28-phase planning sequence.
