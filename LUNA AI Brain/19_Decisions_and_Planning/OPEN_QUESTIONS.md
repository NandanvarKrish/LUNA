# OPEN QUESTIONS

> **Status:** Updated 2026-12-18 following Owner Approval of [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md)  
> **Rule:** Decisions approved by the owner are marked `RESOLVED` (`CONFIRMED`); items awaiting **Apple M5 benchmarks** or **transitive license verification** remain explicitly **OPEN**.

---

## 1. Product & Scope Questions (Critical Path)

| ID | Question | Options / Context | Impacted Docs | Blocking? |
|---|---|---|---|---|
| **OQ-01** | **How should v1 stage the AI-Native Computing Environment?** | **RESOLVED (`CONFIRMED` 2026-12-18):** Staged v1 MVP ships **Background + Floating + Dashboard** first; Full Desktop Shell deferred to `FUTURE` (`DEC-002`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [PRODUCT_IDENTITY.md](../01_Product_Foundation/PRODUCT_IDENTITY.md) | Resolved |
| **OQ-02** | **Which target user persona and OS platform come first?** | **RESOLVED (`CONFIRMED` 2026-12-18):** **macOS-first** (`DEC-021`); primary launch persona = Developer / Power User. | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [TARGET_USERS_AND_USE_CASES.md](../01_Product_Foundation/TARGET_USERS_AND_USE_CASES.md) | Resolved |
| **OQ-03** | **What is the strict MVP feature cutline?** | **RESOLVED (`CONFIRMED` 2026-12-18):** Progressive 6-phase delivery (`DEC-023`); Full Desktop Shell, Windows/Linux, and Plugins deferred (`FUTURE` / Phase 6). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [FEATURE_PRIORITIZATION.md](../02_Feature_Documentation/FEATURE_PRIORITIZATION.md) | Resolved |
| **OQ-04** | **Are legacy MAXX / LUNA v1 assets archived elsewhere?** | **RESOLVED (`CONFIRMED` 2026-12-18):** Proceed as fresh greenfield; no missing legacy v1 files required (`DEC-009`). | [LEGACY_MAXX_AND_V1_CONTEXT.md](../01_Product_Foundation/LEGACY_MAXX_AND_V1_CONTEXT.md) | Resolved |

---

## 2. Technology Stack & Architecture Questions

| ID | Question | Options / Context | Impacted Docs | Blocking? |
|---|---|---|---|---|
| **OQ-05** | **Which Desktop Shell & UI Stack is approved?** | **RESOLVED (`CONFIRMED` 2026-12-18):** **Tauri 2 + React + TypeScript + Tailwind CSS** (+ Vite) (`DEC-013`, `DEC-022`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](../11_Technology_Stack/FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) | Resolved |
| **OQ-06** | **What is the Core Backend Architecture?** | **RESOLVED (`CONFIRMED` 2026-12-18):** **Rust Core + Python AI/ML Sidecar** via **UDS / token-authenticated local IPC** (`DEC-014`, `DEC-022`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md](../11_Technology_Stack/BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md) | Resolved |
| **OQ-07** | **Which Local AI Model Runtime(s) will LUNA standardize on?** | **RESOLVED (`CONFIRMED` 2026-12-18):** **Ollama initially** behind a swappable `ModelRuntime` abstraction (`DEC-012`, `DEC-022`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) | Resolved |
| **OQ-08** | **Which Local Storage & Vector Retrieval Engine is approved?** | **RESOLVED (SQLite + FTS5 `CONFIRMED` 2026-12-18):** `sqlite-vec` evaluation deferred until post-Phase 2 embedding benchmark (`OQ-15`, `DEC-015`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md) | Resolved (FTS5) / Open (`sqlite-vec`) |
| **OQ-09** | **Should LUNA adopt the 16-Subsystem Conceptual Architecture?** | **RESOLVED (`CONFIRMED` 2026-12-18):** Modular 4-plane / 16-subsystem / 17-module boundaries approved (`DEC-018`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) | Resolved |

---

## 3. Local AI & Voice Infrastructure Questions

| ID | Question | Options / Context | Impacted Docs | Blocking? |
|---|---|---|---|---|
| **OQ-10** | **Which existing Ollama models pass benchmarks for each role?** | **PARTIAL (`2026-12-18` OQ-10 Benchmark):** `qwen3:8b` scored **25/32 (78.1%)** with **100%** on selection/args/multi-step/recovery/anti-hallucination/Offline Lock, vs `qwen2.5-coder:7b` **15/32 (46.9%)** (did not emit native `tool_calls`). `qwen3:8b` failed `T3`/injection checks (`0/3`), proving Rust PEP must never trust LLM `user_confirmed`. `qwen3.5:9b` tool-calling & `qwen3-vl:4b` `think=false` still open. | [OQ10_TOOL_CALLING_BENCHMARK_REPORT.md](../12_Local_Infrastructure/OQ10_TOOL_CALLING_BENCHMARK_REPORT.md), [APPLE_M5_BENCHMARK_REPORT.md](../12_Local_Infrastructure/APPLE_M5_BENCHMARK_REPORT.md) | **Yes (Phase 2)** |
| **OQ-11** | **How should VoiceStudio / OmniVoice be integrated?** | **OPEN — SELECTION RECORDED (`DEC-026`), REDISTRIBUTION BLOCKED:** Owner selected **Direct `OmniVoice` in an isolated, reapable worker subprocess** (`1.59 s` load, `0.3631` warm RTF, `~2.82 GB` combined) + **macOS `AVSpeechSynthesizer` fallback** (`32.4 MB` RSS); `VoiceStudio.app` (`AGPLv3`) excluded. Remains **`OPEN`** because `OmniVoice/audio_tokenizer` carries the **Boson Higgs Audio 2 Community License** (Meta Llama 3 derived: UI/docs attribution, notice retention, commercial user-threshold terms), so **weight redistribution & distribution strategy require formal legal review** (`PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md`). *(Blocks Phase 3 production distribution per `DEC-025`/`DEC-026`.)* | [PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md](../12_Local_Infrastructure/PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md), [PHASE3_VOICE_GATE_REVIEW.md](../12_Local_Infrastructure/PHASE3_VOICE_GATE_REVIEW.md), [PHASE3_VOICE_BENCHMARK_REPORT.md](../12_Local_Infrastructure/PHASE3_VOICE_BENCHMARK_REPORT.md) | **Yes (Phase 3 Voice)** |
| **OQ-12** | **Which cached STT engine becomes default vs fallback?** | **OPEN — SELECTION RECORDED (`DEC-026`), VALIDATION & LICENSE GATES OPEN:** Owner selected **`Parakeet TDT 0.6B v3 INT8` (Primary)** (`2.60%` clean / `6.49%` +5 dB SNR WER, `0.0248–0.0300` RTF, zero 10x leak) + **`Faster-Whisper Base` (Fallback)** (`MIT`, `5.19%` clean / `9.09–11.69%` +5 dB SNR WER, `398–483 MB` RSS). Remains **`OPEN`** because: (1) `CC BY 4.0` notice/attribution packaging is unresolved (**redistribution blocked**), and (2) real conversational/noisy-mic STT, `Silero VAD`, and `openWakeWord` benchmarks are unavailable locally (`PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md`). *(Blocks Phase 3 Voice per `DEC-025`/`DEC-026`.)* | [PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md](../12_Local_Infrastructure/PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md), [PHASE3_VOICE_GATE_REVIEW.md](../12_Local_Infrastructure/PHASE3_VOICE_GATE_REVIEW.md), [PHASE3_VOICE_BENCHMARK_REPORT.md](../12_Local_Infrastructure/PHASE3_VOICE_BENCHMARK_REPORT.md) | **Yes (Phase 3 Voice)** |
| **OQ-13** | **What is the approved Voice Activation Policy?** | **RESOLVED (`CONFIRMED` 2026-12-18):** **Wake-Word (`openWakeWord`) + Push-to-Talk** default, with opt-in follow-up window (`DEC-017`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [VOICE_UX_BARGE_IN_AND_SETTINGS.md](../04_Voice_Intelligence/VOICE_UX_BARGE_IN_AND_SETTINGS.md) | Resolved |
| **OQ-14** | **Are Ollama `:cloud` tags strictly disallowed or allowed as opt-in?** | **RESOLVED (`CONFIRMED` 2026-12-18):** Strictly excluded from LUNA core routing (`DEC-011`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) | Resolved |
| **OQ-15** | **Which local embedding model will power Semantic Memory?** | **OPEN — PENDING BENCHMARK:** SQLite FTS5 approved first (`DEC-015`); compact (< 300 MB) embedding model selection deferred until RAG/embeddings phase. | [KNOWLEDGE_RETRIEVAL_AND_INDEXING.md](../08_Memory_and_Knowledge/KNOWLEDGE_RETRIEVAL_AND_INDEXING.md) | Phase 3/4 (RAG) |

---

## 4. Security, Control, Hardware & Planning Questions

| ID | Question | Options / Context | Impacted Docs | Blocking? |
|---|---|---|---|---|
| **OQ-16** | **What are the minimum supported user hardware specs?** | **RESOLVED (`CONFIRMED` 2026-12-18):** 16 GB recommended baseline + 8 GB degraded profile (`DEC-021`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [HARDWARE_CONSTRAINTS_AND_SCALING.md](../12_Local_Infrastructure/HARDWARE_CONSTRAINTS_AND_SCALING.md) | Resolved |
| **OQ-17** | **What permission confirmation tiers are default vs configurable?** | **RESOLVED (`CONFIRMED` 2026-12-18):** `T0` auto; `T1` auto in approved workspace; `T2` explicit confirm; `T3` strong/physical confirm. | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [PERMISSIONS_SANDBOXING_AND_AUDIT.md](../09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md) | Resolved |
| **OQ-18** | **Should Screen Capture include automatic PII/app blacklisting?** | **RESOLVED (`CONFIRMED` 2026-12-18):** Auto-exclude password managers, Keychain, and private/incognito windows by default. | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [VISION_ARCHITECTURE.md](../05_Vision_System/VISION_ARCHITECTURE.md) | Resolved |
| **OQ-19** | **How should third-party plugins be isolated in v1?** | **RESOLVED (`CONFIRMED` 2026-12-18):** Deferred to Phase 6 / `FUTURE` (`DEC-020`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [PLUGIN_AND_EXTENSION_ARCHITECTURE.md](../14_Integrations_and_Plugins/PLUGIN_AND_EXTENSION_ARCHITECTURE.md) | Resolved |
| **OQ-20** | **Is the proposed 28-Phase Planning Roadmap approved?** | **RESOLVED (`CONFIRMED` 2026-12-18):** Both 28-phase planning gate (`DEC-019`) and 6-phase implementation strategy (`DEC-023`) approved. | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [DEVELOPMENT_ROADMAP.md](../16_Development_Roadmap/DEVELOPMENT_ROADMAP.md) | Resolved |
| **OQ-21** | **Should Internet Tools be default-disabled ("Offline Lock ON") at install?** | **RESOLVED (`CONFIRMED` 2026-12-18):** Default **`Offline Lock = ON`**; Internet Tools remain preserved as optional & user-enabled (`DEC-024`). | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [FEATURE_INTERNET_TOOLS.md](../02_Feature_Documentation/FEATURE_INTERNET_TOOLS.md) | Resolved |
| **OQ-22** | **Resolve `PyMuPDF` AGPLv3 vs MIT `LICENSE` compatibility.** | **PARTIALLY RESOLVED — TRANSITIVE LICENSE CHECK OPEN:** Owner approved replacing `PyMuPDF` with **`pypdfium2` + `pdfplumber`** (`DEC-024`); **final transitive license verification of exact package versions remains REQUIRED before Phase 3**. | [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md), [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](../11_Technology_Stack/DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md) | **Yes (Phase 3)** |

---

## 5. Related Documentation

- [DECISION_LOG.md](./DECISION_LOG.md) — Decisions already confirmed or proposed.
- [ASSUMPTIONS_AND_CONSTRAINTS.md](./ASSUMPTIONS_AND_CONSTRAINTS.md) — Known boundaries within which open questions must be answered.
- [DEVELOPMENT_ROADMAP.md](../16_Development_Roadmap/DEVELOPMENT_ROADMAP.md) — Where each open question maps to a planning phase.
- [AGENTS.md](../AGENTS.md) — Requires agents to check this file before making assumptions.
