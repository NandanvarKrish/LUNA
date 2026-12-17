# LUNA MASTER PLAN

> **Document Role:** Single Authoritative Consolidated Master Plan for **LUNA** (formerly **MAXX**)  
> **Location:** `LUNA AI Brain/MASTER_PLAN.md`  
> **Repository State (`VERIFIED`):** Greenfield planning stage (`LICENSE`, stub root `README.md`, and `LUNA AI Brain/` only; **zero application code implemented or tested**).  
> **Status Legend:** `CONFIRMED` | `ACCEPTED DIRECTION` | `PROPOSED` | `UNDECIDED` | `FUTURE` | `LEGACY` | `VERIFIED` | `IMPLEMENTED` *(none yet)*

---

## 1. Executive Summary

**LUNA** (formerly **MAXX**) is an in-planning, startup-grade, **local-first, completely offline-capable, voice-first AI-native computing environment** designed as a desktop application that integrates deeply with the host operating system—without being a separate OS or virtual machine.

Built to surpass passive cloud chatbots, LUNA unifies local language/coding/vision/OCR models, local voice pipelines, adaptive local memory, deterministic OS integration, autonomous multi-step execution, and zero-trust adaptive security into one modular desktop platform. It targets **macOS first** (matching the verified **Apple M5 / 16 GB unified memory / 512 GB SSD** development baseline), with future cross-platform expansion to Windows and Linux.

This `MASTER_PLAN.md` consolidates all **81 existing documents** across `LUNA AI Brain/` and incorporates the latest architectural and product planning direction—explicitly separating **confirmed requirements**, **proposed initialization choices** (including the recommended **Tauri 2 + React/TS + Tailwind + Rust + Python + SQLite/FTS5 + Ollama** stack), **unresolved contradictions/questions**, and **future scope**.

---

## 2. Product Vision

LUNA's vision is to make human-computer interaction **natural, intelligent, private, proactive, and execution-capable** through a local-first AI-native computing environment hosted directly on the user's operating system:

- **Not a Separate OS or VM:** LUNA runs natively on top of macOS (initially) and future host OSes, leveraging host apps, filesystems, windows, and accessibility services rather than replacing the kernel or isolating work in a virtual machine.
- **Four-Surface Progressive Experience:** Supports (1) a quiet **background AI environment**, (2) an ambient **floating assistant interface**, (3) a **full management dashboard**, and (4) an **optional full desktop shell** in the future.
- **Beyond Chatbots:** Understands intent, recalls local context, plans and executes real desktop/coding/file/automation workflows, and **verifies outcomes** before reporting back.
- **Local & Offline by Default:** Core intelligence, voice, vision, memory, and automation run 100% locally without mandatory cloud AI dependencies.

See [PRODUCT_VISION.md](./01_Product_Foundation/PRODUCT_VISION.md) and [PRODUCT_PHILOSOPHY_AND_PRINCIPLES.md](./01_Product_Foundation/PRODUCT_PHILOSOPHY_AND_PRINCIPLES.md).

---

## 3. Product Identity

### 3.1 Consolidated Direction (`ACCEPTED DIRECTION` / Evolution Note)
LUNA is positioned as a **universal AI computing agent and AI-native computing environment** integrating deeply with the host OS across background orchestration, floating assistant UI, management dashboard, and an optional future full desktop shell.

### 3.2 Historical Evolution & Conflict Record (`DEC-002` / `OQ-01`)
Earlier `LUNA AI Brain` planning ([PRODUCT_IDENTITY.md](./01_Product_Foundation/PRODUCT_IDENTITY.md), `DEC-002`) held three options as `UNDECIDED`:
1. *AI Assistant* (companion app)
2. *AI Operating Layer* (previously `PROPOSED` starting tier)
3. *AI-Native Computing Environment* (previously marked `FUTURE`)

**Reconciliation:** The consolidated vision adopts **AI-Native Computing Environment (hosted on the OS)** as the overarching identity while keeping the **optional full desktop shell** explicitly scoped as **`FUTURE`**. The practical v1 MVP execution path—shipping the background environment + floating assistant + management dashboard first as the operating layer stepping-stone—remains documented so complexity stays bounded on 16 GB hardware.

---

## 4. Core Principles

| Principle | Status | Operational Meaning |
|---|---|---|
| **Local-First & Offline Core** | `CONFIRMED` | Core AI, voice, vision, memory, and automation require zero cloud APIs. |
| **Radical Truthfulness & Verification** | `CONFIRMED` | Never falsely claim completion; verify post-conditions and report failures/uncertainties honestly. |
| **Adaptive Permission-Aware Safety** | `CONFIRMED` | AI proposes actions; deterministic security gates authorize execution by risk tier. |
| **16 GB Unified Memory Discipline** | `CONFIRMED` | Strictly budget RAM (1–2 concurrent heavy models max), clean unloading, thermal/battery awareness. |
| **Reuse & Benchmark Before Downloading** | `CONFIRMED` | Benchmark existing local Ollama and Hugging Face assets before pulling new weights. |
| **Voice-First + Hybrid Multimodal Parity** | `CONFIRMED` | Voice is primary, while text, command palette, and visual GUI remain 100% capable. |
| **No Silent Legacy Carryover** | `CONFIRMED` | Reject legacy v1 flat JSON storage and mandatory Gemini API (`LEGACY` MAXX/v1 context). |
| **Plan Before Coding** | `CONFIRMED` | Complete architecture consolidation and resolve critical open questions before implementation. |

See [PRODUCT_PHILOSOPHY_AND_PRINCIPLES.md](./01_Product_Foundation/PRODUCT_PHILOSOPHY_AND_PRINCIPLES.md) and [LEGACY_MAXX_AND_V1_CONTEXT.md](./01_Product_Foundation/LEGACY_MAXX_AND_V1_CONTEXT.md).

---

## 5. Target Audience

1. **Privacy-Conscious Power Users:** Knowledge workers and researchers handling sensitive local files, notes, and screens who refuse mandatory cloud AI uploads.
2. **Software Developers & Technical Builders:** Engineers seeking an autonomous local coding agent, terminal/build screen diagnostics, package insights, and scriptable local workflows.
3. **Hands-Free & Voice-First Multitaskers:** Users driving media, reminders, app switching, and quick capture via natural voice without breaking workflow.
4. **Desktop Automators:** Users turning natural language into scheduled, event-driven local workflows without maintaining brittle shell scripts.
5. **Desktop Gamers (`PROPOSED` / Secondary):** Users benefiting from game library discovery and automated heavy-model unloading ("Game Mode") to reclaim RAM/GPU headroom.

See [TARGET_USERS_AND_USE_CASES.md](./01_Product_Foundation/TARGET_USERS_AND_USE_CASES.md).

---

## 6. Primary Use Cases

- **Autonomous Local Research & File Organization:** Search PDFs/notes offline via hybrid FTS5 + semantic RAG, summarize findings, preview batch moves/renames, execute safely with Trash-first undo journals, and verify counts.
- **Screen-Aware Debugging & Autonomous Coding:** Capture active IDE/terminal error via `glm-ocr:latest` or `qwen3-vl:4b`, route to `qwen2.5-coder:7b` to diagnose/patch within workspace permissions, and run verification tests.
- **Hands-Free Voice Computing:** Wake-word or Push-to-Talk triggers local STT → LUNA Core → OS action (media control, app launch, window tiling, reminder creation) → streamed local TTS with < 200 ms barge-in support.
- **Proactive Event-Driven Automations:** Watch `~/Downloads` or run scheduled daily briefings using lightweight deterministic triggers that yield to foreground voice/RAM limits and pause at approval gates for risky actions.
- **System Health & Package Hygiene:** Inspect 16 GB RAM/swap/battery/SSD usage, identify heavy processes, preview `brew` upgrades with dependency diffs, and enforce thermal/memory budgets.

---

## 7. Complete Feature Scope

All **15 feature domains** documented in [COMPLETE_FEATURE_CATALOG.md](./02_Feature_Documentation/COMPLETE_FEATURE_CATALOG.md) are preserved alongside the expanded capabilities in the consolidated direction:

| # | Feature Domain / Capability | Consolidated Scope Summary | Specification Link |
|---|---|---|---|
| **1** | **AI Assistant, Universal Agent & Autonomous Coding** | NLU, intent routing, adaptive personality, reasoning, multi-step planning, tool calling, autonomous coding agent, honest verification | [FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md](./02_Feature_Documentation/FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md) |
| **2** | **Voice Activation & Control** | Local wake-word, PTT, Silero VAD, DeepFilterNet, local STT/TTS, streaming, barge-in, personalization | [FEATURE_VOICE_ACTIVATION_AND_CONTROL.md](./02_Feature_Documentation/FEATURE_VOICE_ACTIVATION_AND_CONTROL.md) |
| **3** | **Computer Control** | App launch/switch, window management, system settings, accessibility-first control (`AXUIElement`), verified input fallback | [FEATURE_COMPUTER_CONTROL.md](./02_Feature_Documentation/FEATURE_COMPUTER_CONTROL.md) |
| **4** | **Intelligent Automation & Proactive Intelligence** | NL-to-DAG workflows, schedules, file/OS event triggers, proactive suggestions/briefings, retries, approval gates | [FEATURE_AUTOMATION_ENGINE.md](./02_Feature_Documentation/FEATURE_AUTOMATION_ENGINE.md) |
| **5** | **Intelligent File Management** | Search, organize, read/write, safe Trash-first delete, undo journal, PDF/DOCX extraction, scanned OCR, SHA-256 dedupe | [FEATURE_FILE_UTILITIES.md](./02_Feature_Documentation/FEATURE_FILE_UTILITIES.md) |
| **6** | **Intelligent Visual Interaction & Screen Tools** | On-demand screen/window/region capture, OCR, VQA, UI grounding, sensitive-app blackout, volatile RAM wipe | [FEATURE_SCREEN_TOOLS_AND_VISION.md](./02_Feature_Documentation/FEATURE_SCREEN_TOOLS_AND_VISION.md) |
| **7** | **Internet Tools (`Optional` Conflict Noted)** | Web search, static fetch, local summarization, on-demand Playwright automation, gated downloads *(preserved as optional; see Section 31/34)* | [FEATURE_INTERNET_TOOLS.md](./02_Feature_Documentation/FEATURE_INTERNET_TOOLS.md) |
| **8** | **Intelligent System Monitoring** | CPU, 16 GB unified RAM/swap, SSD, battery, thermals, process monitoring, resource governor hooks | [FEATURE_SYSTEM_MONITORING.md](./02_Feature_Documentation/FEATURE_SYSTEM_MONITORING.md) |
| **9** | **Adaptive Security & Privacy** | Risk-tiered confirmations (`T0`–`T3`), path/domain sandboxes, OS Keychain, prompt-injection defense, immutable audit logs, data wipe | [FEATURE_SECURITY_AND_PRIVACY.md](./02_Feature_Documentation/FEATURE_SECURITY_AND_PRIVACY.md) |
| **10** | **Intelligent Package Management** | Installed app/CLI discovery, `brew` (macOS first) / `winget` / `apt`, exact command previews, `T3` confirmation | [FEATURE_PACKAGE_MANAGEMENT.md](./02_Feature_Documentation/FEATURE_PACKAGE_MANAGEMENT.md) |
| **11** | **Intelligent Gaming Hub** | Local library discovery (Steam manifests/apps), Game Mode model unloading, non-intrusive profiles *(no anti-cheat injection)* | [FEATURE_GAMING_HUB.md](./02_Feature_Documentation/FEATURE_GAMING_HUB.md) |
| **12** | **Intelligent Media Hub & Control** | Play/pause/skip, volume, Now Playing status, audio output switching, voice auto-ducking | [FEATURE_MEDIA_CONTROL.md](./02_Feature_Documentation/FEATURE_MEDIA_CONTROL.md) |
| **13** | **Intelligent Productivity System** | Local SQLite tasks, reminders, Markdown notes, daily planning, optional native calendar integration | [FEATURE_PRODUCTIVITY.md](./02_Feature_Documentation/FEATURE_PRODUCTIVITY.md) |
| **14** | **Advanced Adaptive Local Memory** | Working context, session threads + compaction, provenance-tracked long-term facts, hybrid FTS5 + semantic RAG, Incognito & full deletion | [FEATURE_MEMORY_AND_KNOWLEDGE.md](./02_Feature_Documentation/FEATURE_MEMORY_AND_KNOWLEDGE.md) |
| **15** | **Advanced Modular Plugin Ecosystem** | Declarative manifests, capability consent, isolated subprocess/MCP/WASM sandboxes, crash containment | [FEATURE_PLUGIN_AND_EXTENSION_SYSTEM.md](./02_Feature_Documentation/FEATURE_PLUGIN_AND_EXTENSION_SYSTEM.md) |

---

## 8. Feature Prioritization

Aligned with [FEATURE_PRIORITIZATION.md](./02_Feature_Documentation/FEATURE_PRIORITIZATION.md) (`PROPOSED` cutline, mapped to the 6 implementation phases in Section 26):

- **Tier 0 (Foundation — Phases 1–2):** Adaptive Security Policy Gate, System Resource/RAM Monitor, SQLite/FTS5 Core, Local Model Runtime Abstraction, Tauri 2 + React/TS/Tailwind Hybrid Shell.
- **Tier 1 (Core Agent & OS — Phases 3–4):** Local Voice Pipeline (STT/TTS/VAD/PTT/Wake-word), AI Assistant & Autonomous Agent/Coding Loop, Adaptive Memory & Knowledge Base, Safe File Utilities, macOS-First OS Integration & Computer Control Core.
- **Tier 2 (Productivity & Specialized Engines — Phase 5):** Screen Tools & Visual Intelligence, Automation Engine & Proactive Triggers, Productivity System, Media Hub, Package Management, Optional Internet Tools.
- **Tier 3 (Full Environment & Ecosystem — Phase 6 / `FUTURE`):** Modular Plugin Ecosystem, Gaming Hub refinements, Adaptive/Customizable Visual Design themes, Optional Full Desktop Shell, Cross-Platform (Windows/Linux) expansion.

---

## 9. Operating Environment

### 9.1 Verified Development & Benchmarking Baseline (`VERIFIED`)
Inspected on 2026-12-17:
- **Device:** Apple Silicon **Apple M5** (`arm64`, 10 CPU cores)
- **Memory:** **16 GB Unified Memory** (`17,179,869,184` bytes shared across CPU, GPU/Metal, Neural Engine, macOS)
- **Storage:** **512 GB SSD** (`460 Gi` APFS volume, `236 Gi` available)
- **Operating System:** **macOS 27.0.1** (Build `26A434`)

### 9.2 Target OS Strategy (`ACCEPTED DIRECTION` — Updates `DEC-021`)
- **Primary Target:** **macOS first** (Apple Silicon optimized, native TCC permissions, `AppleScript/JXA`, `AXUIElement`, `ScreenCaptureKit`, `CoreAudio`, `brew`).
- **Future Expansion (`FUTURE`):** Cross-platform Windows (`UIA`, `PowerShell`, `SMTC`, `winget`) and Linux (`D-Bus`, `AT-SPI2`, `MPRIS2`, `apt/flatpak`, Wayland-aware limits).
- **Hardware Scaling (`UNDECIDED` minimum spec, `OQ-16`):** Must explicitly define whether 16 GB is the minimum supported target or if 8 GB graceful degradation is required ([HARDWARE_CONSTRAINTS_AND_SCALING.md](./12_Local_Infrastructure/HARDWARE_CONSTRAINTS_AND_SCALING.md)).

---

## 10. User Experience

LUNA uses a **Hybrid User Interface** with **Adaptive and Customizable Visual Design** (`PROPOSED` / `ACCEPTED DIRECTION`) and configurable startup modes:

1. **Background AI Environment:** Lightweight Rust/daemon presence handling hotkeys, schedules, file watchers, and resource guards with minimal idle RAM/CPU.
2. **Floating Assistant Interface:** Non-intrusive voice pill / Spotlight-style quick launcher for instant voice/text queries, live transcripts, and inline approval cards.
3. **Full Management Dashboard:** Main desktop window for multi-thread conversations, autonomous coding diffs, Memory & RAG Inspector, Automation Builder, System/Model Monitor, Security & Audit Log, Productivity, Media, and Gaming Hub.
4. **Optional Full Desktop Shell (`FUTURE`):** Intent-centric full workspace mode built once core engines stabilize.
5. **Transparency & Accessibility:** Every `T1` batch / `T2` / `T3` action displays an inspectable diff/command preview; live mic and screen-capture indicators are always visible; full keyboard navigation and reduced-motion accessibility are mandatory ([DESKTOP_UX_AND_INTERACTION_MODES.md](./13_UI_UX/DESKTOP_UX_AND_INTERACTION_MODES.md), [TRANSPARENCY_CONFIRMATION_AND_FEEDBACK_UX.md](./13_UI_UX/TRANSPARENCY_CONFIRMATION_AND_FEEDBACK_UX.md), [ACCESSIBILITY_AND_MULTIMODAL_DESIGN.md](./13_UI_UX/ACCESSIBILITY_AND_MULTIMODAL_DESIGN.md)).

---

## 11. AI Intelligence Architecture

LUNA's cognitive engine separates **deterministic fast-paths** from **local LLM reasoning** inside a strict **Context → Route → Plan → Gate → Execute → Verify → Respond** loop:

- **Intent Triage & Intelligent Model Routing:** Simple commands (play/pause, mute, timer) bypass heavy LLMs (< 50 ms); reasoning, coding, vision, and OCR route to the smallest capable local model ([MODEL_ROUTING_AND_ORCHESTRATION.md](./03_AI_Intelligence/MODEL_ROUTING_AND_ORCHESTRATION.md)).
- **Adaptive Personality:** Adjusts brevity and structure by modality (crisp 1–3 sentence phrasing for TTS; rich markdown, clickable paths, and diffs in visual UI) and user preferences ([PERSONALITY_AND_CONVERSATION_DESIGN.md](./03_AI_Intelligence/PERSONALITY_AND_CONVERSATION_DESIGN.md)).
- **Autonomous Coding Agent:** Routes workspace code analysis, generation, refactoring, and test-fixing to `qwen2.5-coder:7b` (candidate), constrained to authorized project paths and diff previews.
- **Proactive Intelligence:** Event-triggered and scheduled check-ins (e.g., missed reminders, morning plan, memory/disk alerts) using deterministic triggers first so LLMs only wake when genuinely needed.
- **Post-Action Verification (`CONFIRMED`):** Every mutating tool returns structured state evidence; responses are strictly forbidden from fabricating unverified success.

See [AI_ARCHITECTURE.md](./03_AI_Intelligence/AI_ARCHITECTURE.md).

---

## 12. Local AI Model Strategy

### 12.1 Verified Existing Local Ollama Inventory (`VERIFIED` on Disk — Assignments `PROPOSED`)
| Model | Size | Candidate Role (`PROPOSED`) | Status |
|---|---:|---|---|
| `qwen3.5:9b` | 7.6 GB | Primary reasoning, multi-step planning, synthesis | Candidate (`OQ-10`) |
| `qwen3:8b` | 5.2 GB | Faster general-purpose & medium-RAM alternative | Candidate (`OQ-10`) |
| `qwen2.5-coder:7b` | 4.7 GB | Autonomous coding, scripts, debugging, package help | Candidate (`OQ-10`) |
| `qwen3-vl:4b` | 3.3 GB | Visual Q&A, screen understanding, Tier 3 UI grounding | Candidate (`OQ-10`) |
| `glm-ocr:latest` | 2.7 GB | OCR for terminal errors, screenshots, scanned PDFs | Candidate (`OQ-10`) |

### 12.2 Critical Constraints & Gaps
- **Runtime Strategy (`PROPOSED`):** Start with **Ollama** via a unified `ModelRuntime` abstraction layer, leaving room to benchmark/add Apple **MLX** (macOS speed) or **`llama.cpp`** (embedded cross-platform) later.
- **`:cloud` Tag Exclusion (`PROPOSED`):** The 7 `:cloud` entries observed in `ollama list` must be filtered out of LUNA's local router (`DEC-011`).
- **1–2 Concurrent Model Limit (`PROPOSED`):** On 16 GB unified memory (with ~3.5–4.5 GB macOS + ~2.5–5 GB user apps), heavy models like `qwen3.5:9b` (7.6 GB) run solo and swap sequentially with `qwen3-vl:4b` or heavy TTS ([RESOURCE_MANAGEMENT.md](./12_Local_Infrastructure/RESOURCE_MANAGEMENT.md)).
- **Embedding Model Gap (`OQ-15`):** No compact embedding model is currently installed; evaluate whether FTS5 ships first or benchmark one < 300 MB local embedding model after owner approval.

See [LOCAL_AI_MODELS.md](./12_Local_Infrastructure/LOCAL_AI_MODELS.md) and [MODEL_BENCHMARKING_AND_EVALUATION.md](./12_Local_Infrastructure/MODEL_BENCHMARKING_AND_EVALUATION.md).

---

## 13. Voice Architecture

End-to-end local voice pipeline ([VOICE_ARCHITECTURE.md](./04_Voice_Intelligence/VOICE_ARCHITECTURE.md), [VOICE_PIPELINE_AND_AUDIO_PROCESSING.md](./04_Voice_Intelligence/VOICE_PIPELINE_AND_AUDIO_PROCESSING.md)):

- **Capture & Pre-Processing (`UNDECIDED` candidates):** `sounddevice` / CoreAudio (16 kHz PCM ring buffer) → optional `DeepFilterNet` noise suppression → `openWakeWord` / Push-to-Talk gate → `Silero VAD` endpointing & barge-in detection.
- **Verified Local HF Voice Cache (`VERIFIED` on Disk; Runtime `UNVERIFIED`):**
  - **STT:** `Parakeet TDT 0.6B v3 INT8` (660 MB, `PROPOSED` primary candidate), `Faster-Whisper Large V3 Turbo` (1.5 GB), `Whisper Tiny ONNX` (285 MB), `Faster-Whisper Base` (141 MB).
  - **TTS:** `k2-fsa/OmniVoice` (3.1 GB cache, tested via **VoiceStudio** at ~7 GB peak generation RAM).
- **Key Unresolved Voice Risks (`OQ-11`, `OQ-12`, `OQ-13`):**
  - Stale `.incomplete` blobs exist in HF `blobs/` and must be integrity-checked before use.
  - VoiceStudio programmatic API availability is **unverified**.
  - **~7 GB OmniVoice RAM spike** collides with `qwen3.5:9b` (7.6 GB) on 16 GB RAM—requiring sequential offload, direct quantized inference, or a fast < 300 MB TTS fallback for short confirmations.

See [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](./04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md).

---

## 14. Memory and Knowledge Architecture

Four-tier local memory hierarchy ([MEMORY_ARCHITECTURE.md](./08_Memory_and_Knowledge/MEMORY_ARCHITECTURE.md)):

1. **Short-Term Working Context (RAM only):** Active turn, focused window metadata, ephemeral OCR—discarded after turn.
2. **Session & Conversation Memory (SQLite):** Threaded chat history, tool traces, and rolling summarization to respect 4k–8k context limits; disabled in **Incognito Mode**.
3. **Long-Term Adaptive Memory (SQLite):** User preferences, workspace habits, recurring facts with explicit **provenance** (`source_turn_id`, timestamp) and conflict-superseding updates.
4. **Local Knowledge Base / RAG (SQLite FTS5 + Vector Index):** Incremental hash-checked ingestion (`PyMuPDF` license-checked or `pypdfium2`, `python-docx`, Markdown) combining **SQLite FTS5 (BM25)** lexical search and optional local vector similarity (`sqlite-vec`, `OQ-08`) via Reciprocal Rank Fusion ([KNOWLEDGE_RETRIEVAL_AND_INDEXING.md](./08_Memory_and_Knowledge/KNOWLEDGE_RETRIEVAL_AND_INDEXING.md)).

---

## 15. Agent and Task Orchestration

- **Typed Tool Contracts:** Every tool exposes strict JSON Schema parameters, `risk_tier` (`T0`–`T3`), `idempotent` flag, and a deterministic `verifier_fn`.
- **Bounded Tool Injection:** Only the 8–15 intent-relevant tools are injected per turn so 4B–9B models maintain high JSON accuracy.
- **Plan-Act-Verify State Machine:** `Planning` → `ToolProposed` → `SecurityCheck` → (`AwaitingApproval`) → `Executing` → `Verifying` → `Planning/FinalResponse`, capped at `max_steps` with safe cancellation.
- **Untrusted Data Isolation:** File, OCR, and web outputs are delimited as untrusted observations to block indirect prompt injection.

See [AGENT_EXECUTION_AND_TOOL_CALLING.md](./03_AI_Intelligence/AGENT_EXECUTION_AND_TOOL_CALLING.md).

---

## 16. OS Integration

**macOS-first** deep host integration isolated behind platform ports ([OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](./06_Computer_Control/OS_INTEGRATION_MACOS_WINDOWS_LINUX.md)):

- **macOS Primary Stack:** `AXUIElement` (Accessibility Tree), `AppleScript/JXA` (`osascript`), `NSWorkspace`, `CGEvent`, `ScreenCaptureKit`, `CoreAudio`, and **TCC** permission tracking (Microphone, Accessibility, Screen Recording, Automation, Files).
- **Signing Requirement:** Proper macOS app signing/notarization is essential so TCC grants persist across builds and updates.
- **Future OS Adapters (`FUTURE`):** Windows (`PowerShell`, `UIA`, `SendInput`, `SMTC`, UIPI elevation checks) and Linux (`D-Bus`, `AT-SPI2`, `MPRIS2`, PipeWire/Wayland security portal degradation).

---

## 17. Computer Control

Four-tier escalation ladder ([COMPUTER_CONTROL_ARCHITECTURE.md](./06_Computer_Control/COMPUTER_CONTROL_ARCHITECTURE.md)):

1. **Tier 1 — Native OS / App APIs & CLI:** Deterministic (`open`, `AppleScript`, `CoreAudio`, `brew`).
2. **Tier 2 — Semantic Accessibility Tree:** Query `AXUIElement` roles/labels and invoke semantic actions without blind coordinates.
3. **Tier 3 — Visual Grounding Fallback:** Window capture + Retina DPI coordinate normalization + `qwen3-vl:4b` / OCR + synthetic input (`CGEvent` / `PyAutoGUI`), gated by confirmation.
4. **Tier 4 — Mandatory Verification:** Re-query focused app, window frame, element value, or visual diff before claiming completion.

**Explicit Honesty Boundary:** LUNA never promises universal GUI control over games, custom WebGL canvases, DRM windows, or OS security/TCC dialogs.

---

## 18. Automation Engine

Declarative, stateful workflow execution ([AUTOMATION_ARCHITECTURE.md](./07_Automation_Engine/AUTOMATION_ARCHITECTURE.md), [WORKFLOW_EXECUTION_AND_TRIGGERS.md](./07_Automation_Engine/WORKFLOW_EXECUTION_AND_TRIGGERS.md)):

- **NL-to-Workflow DAG Compiler:** Compiles natural language into inspectable, schema-validated step graphs (no arbitrary unreviewed `eval`).
- **Triggers:** Manual/voice, cron/interval schedules (with sleep/wake catch-up), one-shot reminders, debounced FSEvents file watchers, and OS/app lifecycle events.
- **Resource & Safety Governance:** Yields AI steps to foreground voice/RAM pressure; enforces `max_iterations`, exponential backoff retries, crash checkpoints, and `WAITING_APPROVAL` pauses before destructive steps.

---

## 19. Security and Privacy

**Adaptive, Zero-Trust Security Architecture** ([SECURITY_ARCHITECTURE.md](./09_Security_and_Privacy/SECURITY_ARCHITECTURE.md), [PERMISSIONS_SANDBOXING_AND_AUDIT.md](./09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md)):

- **Deterministic Policy Enforcement Point (PEP):** Zero LLM judgment in security decisions; AI can never self-approve or edit security policies.
- **Adaptive Four-Tier Risk Model (`T0`–`T3`):**
  - `T0` Read-only within authorized scopes (auto-allowed).
  - `T1` Reversible local writes with undo journal (quick/single auto-allow; batch diff preview).
  - `T2` OS UI control, app changes, optional network, workflows (session/scoped prompt).
  - `T3` Destructive/privileged (`unlink`, `brew install/uninstall`, force-quit, bulk memory wipe) — **always explicit physical/user confirmation**.
- **Privacy & Threat Controls:** Path canonicalization (anti-symlink/traversal), `argv`-only execution (zero shell injection), sensitive-app screen blackout (`OQ-18`), OS Keychain for secrets, append-only `audit_log`, volatile RAM-only raw audio/screenshots, and one-click data wipe ([PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md](./09_Security_and_Privacy/PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md)).

---

## 20. Plugin Architecture

Modular, fault-isolated extension ecosystem (`PROPOSED` / Tier 3 / `OQ-19`) ([PLUGIN_AND_EXTENSION_ARCHITECTURE.md](./14_Integrations_and_Plugins/PLUGIN_AND_EXTENSION_ARCHITECTURE.md)):

- **Declarative Manifests (`luna-plugin.json`):** Static declaration of tools, JSON Schemas, `risk_tier`, and requested capabilities inspected before any code runs.
- **Out-of-Process Sandboxing (`UNDECIDED`):** Isolated subprocesses (JSON-RPC / MCP-compatible stdio under macOS `sandbox-exec`) or WebAssembly (`wasmtime`), with strict IPC timeouts and zero direct SQLite/Keychain access.
- **Lifecycle:** `Discovered` → `PendingApproval` → `Enabled` → `Running/Suspended` → `Disabled/Uninstalled`.

---

## 21. Proposed Technical Stack

The table below documents the **recommended initialization stack (`PROPOSED` — Subject to Validation and Owner Sign-Off)**, including architectural reasoning, alternatives, and unresolved choices:

| Layer | Proposed Initialization Choice | Status | Architectural Reasoning | Alternatives Considered | Unresolved / Validation Items |
|---|---|---|---|---|---|
| **Desktop Framework** | **Tauri 2** | `PROPOSED` | Native WKWebView keeps shell ~50–150 MB RAM vs 300–600+ MB Electron—vital on 16 GB M5 | Electron, Native SwiftUI/AppKit | WebView quirks; macOS signing/TCC bundling (`OQ-05`) |
| **Frontend UI** | **React + TypeScript** (+ Vite) | `PROPOSED` | Strong type contracts with Rust/Python schemas, rapid dashboard & overlay iteration | Svelte 5, SolidJS, SwiftUI | Re-render optimization for streaming tokens (`OQ-05`) |
| **UI Styling** | **Tailwind CSS** | `PROPOSED` | Fast design tokens, theme customization, compact CSS bundle | CSS Modules, Panda CSS | Exact state/animation helpers (Zustand, Framer Motion, Lucide) (`OQ-05`) |
| **Core Orchestrator & OS Integration** | **Rust** (Tauri host) | `PROPOSED` | Memory-safe low-overhead daemon, native macOS FFI/hotkeys/tray, security PEP & IPC router | Pure Python host, Swift + Python | Exact boundary split with Python sidecar (`OQ-06`) |
| **AI / ML & Voice Engines** | **Python** sidecar | `PROPOSED` | Unmatched local ecosystem (`sherpa-onnx`, `faster-whisper`, `OmniVoice`, `Silero VAD`, `DeepFilterNet`, `python-docx`) | Pure Rust ML (immature voice/TTS libs) | Sidecar bundling size (~150–300 MB) & crash watchdog (`OQ-06`) |
| **Local Database** | **SQLite** (WAL mode) | `PROPOSED` | Single-file ACID persistence, minimal RAM, replaces `LEGACY` flat JSON | DuckDB, Postgres, LanceDB | Optional SQLCipher at-rest encryption (`OQ-08`) |
| **Full-Text Search** | **SQLite FTS5** | `PROPOSED` | Zero-dependency built-in BM25 lexical search in same DB | Tantivy, Whoosh | Tuning tokenizers for code + prose |
| **Semantic Vector Search** | `sqlite-vec` *(candidate)* | `UNDECIDED` | Keeps relational + FTS5 + vectors atomic in one SQLite file | LanceDB, Qdrant local, FTS5-only initially | Benchmarks & compact local embedding model (`OQ-08`, `OQ-15`) |
| **Local AI Runtime** | **Ollama initially** (behind abstraction) | `PROPOSED` | Zero duplicate downloads; all 5 existing models already reside in Ollama | `llama.cpp` embedded, Apple `MLX` (`mlx-lm`) | Benchmark Ollama vs MLX/llama.cpp speed & RAM (`OQ-07`) |
| **IPC Communication** | **Secure local IPC** | `PROPOSED` | Tauri typed commands (UI ↔ Rust) + authenticated loopback HTTP/WebSocket or Unix Domain Socket (Rust ↔ Python) | gRPC, stdio-only | Select UDS/stdio vs FastAPI localhost with per-boot token (`OQ-06`) |
| **Configuration** | **TOML / JSON** | `PROPOSED` | Human-editable static config (`TOML`) + structured schemas/manifests (`JSON`), while runtime state stays in SQLite | YAML | Define strict precedence (TOML defaults vs SQLite user overrides) |
| **Local Storage** | **SQLite + LUNA-managed files** | `PROPOSED` | Relational/index state in SQLite; media/exports/logs/plugins in structured App Support dirs; secrets in OS Keychain | Legacy JSON-only (`REJECTED`) | Disk quotas & cache cleanup rules |
| **Document Parsing** | `PyMuPDF` *(flagged)* / `python-docx` | `UNDECIDED` | Fast PDF/DOCX extraction | `pypdfium2` + `pdfplumber` (permissive license) | **License check:** `PyMuPDF` AGPLv3 vs LUNA MIT `LICENSE` |

See [TECHNOLOGY_STACK_EVALUATION.md](./11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md) and its 3 child evaluation files.

---

## 22. High-Level Architecture

LUNA organizes **16 conceptual subsystems** into four cleanly separated layers, mapped onto the proposed **Tauri 2 + Rust + Python + SQLite + Ollama** initialization stack:

```mermaid
flowchart TB
    subgraph UI["Frontend Layer (Tauri 2 WebView: React + TS + Tailwind)"]
        FLOAT["Floating Assistant Pill / Palette"]
        DASH["Full Management Dashboard"]
        AUTH["Approval & Diff Preview Modals"]
    end

    subgraph RUST["Rust Core Host & Security Layer (LUNA Core)"]
        BUS["Event Bus & Session Coordinator"]
        PEP["Security & Permission Engine (T0-T3 PEP + Audit)"]
        OS["macOS OS Integration (AXUIElement / TCC / Hotkeys / Tray)"]
        MON["System Monitoring & 16GB RAM Guard"]
        PLUG["Plugin Sandbox Supervisor"]
    end

    subgraph PY["Python AI / Voice / Specialized Sidecar (Secure Local IPC)"]
        AI["AI Intelligence, Router & Coding Agent"]
        VOICE["Voice Engine (VAD, Wake-Word, STT, TTS)"]
        VIS["Vision Engine (Capture, glm-ocr, qwen3-vl)"]
        AUTO["Automation DAG Runner & File/Doc/Web Tools"]
    end

    subgraph DATA["Local Storage & Model Runtime"]
        DB["SQLite + FTS5 + (sqlite-vec) + TOML/JSON + Keychain"]
        OLLAMA["Ollama Local Runtime (1-2 Model Residency Cap)"]
    end

    UI <-->|Tauri Typed IPC| BUS
    BUS <--> PEP
    PEP --> OS
    PEP --> PLUG
    BUS <-->|Secure Local IPC (UDS/Token)| AI
    MON -->|Memory/Thermal Signals| BUS
    MON -->|Load/Unload Guard| OLLAMA
    AI <--> OLLAMA
    VOICE <--> BUS
    VIS <--> PEP
    AUTO <--> PEP
    BUS <--> DB
    AI <--> DB
```

See [SYSTEM_ARCHITECTURE.md](./10_System_Architecture/SYSTEM_ARCHITECTURE.md), [SUBSYSTEM_RESPONSIBILITIES_AND_INTERFACES.md](./10_System_Architecture/SUBSYSTEM_RESPONSIBILITIES_AND_INTERFACES.md), and [END_TO_END_REQUEST_LIFECYCLES.md](./10_System_Architecture/END_TO_END_REQUEST_LIFECYCLES.md).

---

## 23. Local Backend and Database

- **Backend Split (`PROPOSED`):** Rust manages deterministic OS state, security enforcement, IPC routing, tray/hotkeys, and sidecar supervision; Python hosts ML/audio/document/Playwright libraries as a managed local worker that shuts down cleanly with the app.
- **Database Engine (`PROPOSED`):** Single SQLite database (`WAL` mode enabled, `PRAGMA foreign_keys = ON`) with versioned SQL migrations and pre-migration backups.
- **Core Schema Groups:** `conversations`/`messages`, `memories` (+ FTS5), `indexed_roots`/`documents`/`doc_chunks` (+ FTS5/vector), `tasks`/`reminders`/`notes`, `automations`/`automation_runs`, `permission_grants`/`audit_log`, `file_undo_journal`, and `model_registry`.

See [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](./08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md).

---

## 24. Data Storage Strategy

- **SQLite (`luna.db`):** Structured state, conversations, memories, RAG chunks, automations, tasks, and append-only audit logs.
- **TOML / JSON Config:** Static defaults, user workspace config, and plugin manifests (`luna-plugin.json`).
- **LUNA-Managed Directories:** Versioned DB backups, rotated JSONL logs (100 MB cap), staged downloads, and plugin directories inside OS Application Support.
- **OS Keychain:** Secrets and optional integration tokens (never stored in SQLite or TOML).
- **Volatile RAM Only:** Live microphone PCM buffers and on-demand screen captures (wiped immediately after inference).
- **External Shared Model Caches:** Reuse existing Ollama blobs and Hugging Face caches without duplicating multi-GB files.

---

## 25. Performance Requirements

Target benchmarks (`PROPOSED` — require empirical measurement on Apple M5 16 GB):
- **Idle Desktop + Background Environment:** < 200–350 MB RAM total (when heavy LLMs/TTS are unloaded), < 2–5% CPU if wake-word active (~0.5% PTT-only).
- **Deterministic Commands (Media/App/DB Search):** < 50–200 ms end-to-end.
- **Hybrid RAG Retrieval (50k chunks):** < 100 ms.
- **Security Policy Check:** < 5 ms per tool call.
- **Voice Barge-In Stop Latency:** < 200 ms audio halt.
- **Warm LLM First Token:** < 1.5 s target on Apple M5 (`PROPOSED`).
- **16 GB RAM Safety Ceiling:** Automatic idle TTL unloading and emergency eviction on macOS `memory_pressure = Warn/Critical`.

---

## 26. Development Roadmap

### 26.1 Relationship Between the 28-Phase Planning Roadmap & 6-Phase Implementation Strategy
- **Pre-Code Planning Gate (Phases 01–28):** Governed by [DEVELOPMENT_ROADMAP.md](./16_Development_Roadmap/DEVELOPMENT_ROADMAP.md), culminating in **Phase 28 (Final Architecture Review and Approval)**.
- **Post-Approval Implementation Strategy (6 Phases Below):** Executes the build incrementally once blocking decisions (`OQ-01`–`OQ-20`) are signed off.

### 26.2 Phased Implementation Plan (`PROPOSED`)

#### Phase 1: Foundation
- **Objective:** Establish the desktop shell, Rust core orchestrator, secure IPC, TOML/JSON config, SQLite + FTS5 storage, deterministic `T0`–`T3` security gate, and system/RAM telemetry guard.
- **Major Components:** Tauri 2 + React/TS/Tailwind app shell, Rust core hub & IPC server, SQLite schema + migration runner, Security PEP + audit log, System Monitoring collector, settings & privacy dashboard.
- **Dependencies:** Owner sign-off on stack (`OQ-05`, `OQ-06`, `OQ-08`), `PyMuPDF` license resolution, and minimum spec (`OQ-16`).
- **Deliverables:** Runnable offline desktop skeleton (tray, palette, dashboard), working SQLite migrations, functional Permission/Audit UI, and live Apple M5 RAM monitor.
- **Testing Requirements:** Unit tests for path canonicalizer, `T0`–`T3` policy evaluator, SQLite WAL migrations, IPC contract tests, and red-team path-traversal checks.
- **Exit Criteria:** Zero-trust PEP blocks unapproved mutations deterministically; idle footprint < 250 MB; 100% offline startup passes.

#### Phase 2: Local AI Agent & Memory Foundation *(Reordered from Original Phase 3 per `DEC-025`)*
- **Objective:** Implement local text-only AI conversations, SQLite-backed session and memory CRUD with FTS5 search, the `ModelRuntime` residency governor (1–2 model cap, unload/load, `think: false`), structured response handling, and Dashboard/Floating UI integration.
- **Major Components:** Conversation & session persistence (`conversations`, `messages`, `messages_fts`), structured long-term memory CRUD + FTS5 (`memories`, `memories_fts`), `ModelRuntime` residency governor & `keep_alive` eviction, structured response/proposal validation, and Dashboard/Floating UI panels.
- **Dependencies:** Phase 1 Foundation (`DEC-022`, `DEC-024`, `DEC-025`). *(Zero voice, embeddings, RAG, PDF, or OS side-effect dependencies.)*
- **Deliverables:** Working local multi-turn text chat, session switcher, memory inspector/search via FTS5, live model residency & unload controls, and graceful error/unavailable-model UI states.
- **Testing Requirements:** SQLite conversation/memory CRUD & FTS5 tests, `ModelRuntime` residency & `:cloud` exclusion tests, PEP security boundary tests, and Ollama connectivity verification.
- **Exit Criteria:** Multi-turn text conversations & memory FTS5 work 100% offline with `Offline Lock = ON`, `think: false` default, and zero regressions to Phase 1 PEP controls.

#### Phase 3: Local AI and Voice *(Deferred from Original Phase 2 per `DEC-025`)*
- **Objective:** Integrate local voice intelligence—STT, VAD, wake-word/PTT, TTS (`OmniVoice`/fallback), barge-in, and the floating voice pill—preserving all original Phase 2 voice scope without modification.
- **Major Components:** `sounddevice` + `DeepFilterNet` + `Silero VAD` + `openWakeWord`/PTT + `Parakeet`/`Faster-Whisper` STT + `OmniVoice`/Two-Tier TTS, `< 200 ms` barge-in, floating voice pill, and emergency RAM eviction hook.
- **Dependencies:** Phase 2; empirical Apple M5 voice benchmarks (`OQ-11`, `OQ-12`).
- **Deliverables:** Verified STT/TTS benchmarks, working offline voice-to-LLM-to-voice turn loop, live mic indicator, and 16 GB RAM contention soak verification.
- **Testing Requirements:** STT WER/latency tests, `< 200 ms` barge-in test, 16 GB RAM LLM+TTS soak test, and offline-only voice verification.
- **Exit Criteria:** Voice & text chat run 100% offline without OOM/swap thrashing on 16 GB M5; VoiceStudio/OmniVoice RAM strategy verified.

#### Phase 4: OS Intelligence
- **Objective:** Implement macOS-first OS integration, 4-tier Computer Control, Screen Tools & Visual Intelligence, and System/Package Management.
- **Major Components:** macOS `AXUIElement`, `AppleScript/JXA`, `ScreenCaptureKit`/`mss`, Retina DPI normalizer, `glm-ocr:latest` & `qwen3-vl:4b` vision pipeline, sensitive-app privacy blocklist, emergency abort kill switch, `brew`/app discovery & previewed package management.
- **Dependencies:** Phase 3; TCC signing setup and screen blocklist rules (`OQ-18`).
- **Deliverables:** App launch/window management, verified AX & visual-fallback control, on-demand screen OCR/VQA, and preview-gated `brew` workflows.
- **Testing Requirements:** macOS TCC denial/recovery tests, Retina 1x/2x click accuracy tests, sensitive-window blackout tests, post-action state verification probes.
- **Exit Criteria:** Control actions verify OS state reliably, protected windows never leak pixels, and kill switch halts synthetic input immediately.

#### Phase 5: Productivity and Specialized Engines
- **Objective:** Deliver daily-use specialized engines: Automation Engine, Proactive Intelligence, Productivity System, Media Hub, and Optional Internet Tools.
- **Major Components:** NL-to-DAG workflow compiler, cron/file-watcher runner with crash recovery, tasks/reminders/notes + daily briefings, macOS Media/CoreAudio adapter + voice auto-ducking, static HTTP + on-demand isolated Playwright browser + download staging.
- **Dependencies:** Phases 3 & 4; confirmation policy (`OQ-17`).
- **Deliverables:** Working background automations with approval queues, local tasks/reminders/notes, voice-controlled media + ducking, and optional Offline-Lock-gated web search/summarization.
- **Testing Requirements:** Scheduler sleep/wake catch-up tests, workflow crash/retry tests, web prompt-injection sanitization tests, offline-lock block verification.
- **Exit Criteria:** All 12 Tier 0–2 feature domains work cohesively offline (with web tools strictly optional and gated).

#### Phase 6: Full LUNA Environment
- **Objective:** Complete the modular Plugin Ecosystem, Gaming Hub, Adaptive/Customizable Visual Design, Optional Full Desktop Shell (`FUTURE`), and Cross-Platform (Windows/Linux) expansion.
- **Major Components:** Plugin manifest loader & out-of-process sandbox (`OQ-19`), Gaming Hub manifest discovery & Game Mode model eviction, theme/layout customization engine, optional full desktop shell mode, Windows/Linux OS adapters.
- **Dependencies:** Phase 5 stability; plugin sandbox decision (`OQ-19`) & cross-platform target timing.
- **Deliverables:** Signed/notarized macOS `.dmg` release, extensible plugin SDK, Gaming Hub, adaptive UI themes, and cross-platform roadmap execution.
- **Testing Requirements:** Plugin sandbox escape & crash-containment tests, Game Mode RAM reclamation test, full 5-layer regression & 8-hour soak test.
- **Exit Criteria:** Production release readiness verified across all security, truthfulness, performance, and packaging gates.

---

## 27. Testing Strategy

Five-layer verification pyramid ([TESTING_STRATEGY.md](./15_Testing_and_Quality/TESTING_STRATEGY.md), [AI_VOICE_AND_ACTION_VERIFICATION.md](./15_Testing_and_Quality/AI_VOICE_AND_ACTION_VERIFICATION.md)):
1. **Unit & Schema Tests:** Deterministic policies, path guards, SQLite migrations, workflow state machine.
2. **Integration & IPC Tests:** Tauri ↔ Rust ↔ Python IPC, SQLite WAL + FTS5, scheduler crash recovery, plugin isolation.
3. **Security Red-Team Suite:** Symlink/traversal escapes, `argv` injection, indirect prompt injection, TCC failures, fail-closed checks.
4. **AI, Vision & Voice Evals:** Tool JSON validity, **0% false-completion tolerance**, OCR/VQA accuracy, STT WER, barge-in latency.
5. **16 GB Resource & Soak Tests:** Concurrent model pressure, `OmniVoice` peak contention, thermal throttling, battery drain, offline enforcement.

---

## 28. Deployment and Packaging

- **macOS Distribution (`PROPOSED`):** Signed and notarized `.app` inside `.dmg` with Hardened Runtime and explicit TCC usage strings (`Info.plist`) so permissions persist across upgrades ([PACKAGING_DISTRIBUTION_AND_UPDATES.md](./17_Deployment_and_Maintenance/PACKAGING_DISTRIBUTION_AND_UPDATES.md)).
- **Zero-Duplicate Model Onboarding:** First-run wizard scans existing Ollama and Hugging Face caches, validates integrity, and binds directly without re-downloading weights.
- **Maintenance & Data Portability:** Pre-migration SQLite auto-backups, Storage Inspector for model/log cleanup, human-readable data export, and clean uninstall preserving shared Ollama/HF caches unless explicitly selected ([OPERATIONS_MAINTENANCE_AND_MIGRATIONS.md](./17_Deployment_and_Maintenance/OPERATIONS_MAINTENANCE_AND_MIGRATIONS.md)).

---

## 29. Documentation Architecture

`LUNA AI Brain/` serves as the permanent, portable single source of truth (**82 Markdown documents** including this `MASTER_PLAN.md` across root + 19 domain folders):
- **Root Entry:** [README.md](./README.md), [MASTER_INDEX.md](./MASTER_INDEX.md), `MASTER_PLAN.md` *(this document)*, [PROJECT_CONTEXT.md](./PROJECT_CONTEXT.md), [AGENTS.md](./AGENTS.md), [CHANGELOG.md](./CHANGELOG.md).
- **Knowledge Map:** [KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md](./10_System_Architecture/KNOWLEDGE_GRAPH_AND_DOCUMENT_MAP.md).
- **Governance:** [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md), [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md), [ASSUMPTIONS_AND_CONSTRAINTS.md](./19_Decisions_and_Planning/ASSUMPTIONS_AND_CONSTRAINTS.md).

---

## 30. Risks and Mitigation

| Risk | Severity | Mitigation |
|---|---|---|
| **16 GB RAM Contention (`qwen3.5:9b` 7.6 GB + `OmniVoice` ~7 GB)** | **Critical** | Enforce 1–2 model residency cap, sequential LLM↔TTS/VLM swapping, fast < 300 MB TTS fallback, and `MemoryWarn` emergency eviction. |
| **VoiceStudio API Absence / Corrupt HF `.incomplete` Blobs** | **High** | Audit HF snapshot checksums and verify direct `k2-fsa/OmniVoice` inference before relying on VoiceStudio IPC. |
| **`PyMuPDF` AGPLv3 vs MIT `LICENSE` Conflict** | **High** | Evaluate permissive `pypdfium2` + `pdfplumber` before locking Phase 3 document processing. |
| **macOS TCC Resets & Unsigned Dev Friction** | **High** | Plan Apple Developer ID signing/notarization early; detect missing TCC cleanly and instruct user without silent loops. |
| **Indirect Prompt Injection (Web / PDF / Screen OCR)** | **High** | Tag untrusted inputs cleanly; enforce deterministic `T0`–`T3` policy engine with explicit human approvals on `T2`/`T3`. |
| **Proactive Polling Battery / Thermal Drain on Fanless M5** | **Medium** | Use OS event hooks and scheduled batches instead of continuous background LLM inference. |
| **Small Model (4B–9B) Tool-Calling Drift** | **Medium** | Bounded per-turn tool schemas (8–15 tools), strict JSON validation, and mandatory post-action verifiers. |

---

## 31. Constraints & Recorded Contradictions

### 31.1 Confirmed Hard Constraints
- Desktop app only (not a separate OS/VM); core AI 100% local/offline; zero mandatory cloud AI (`:cloud` Ollama tags excluded).
- Development hardware ceiling: Apple M5, 16 GB unified memory, 512 GB SSD (`236 Gi` free), macOS 27.0.1.
- Zero false completion claims; verify before reporting success.
- No implementation code, dependency installation, or model downloads until planning approval.

### 31.2 Identified Tensions / Contradictions (Explicitly Preserved)
1. **Completely Offline Operation vs Preserved Internet Tools (`CONFLICT-01`):** This consolidation calls for *"completely offline operation"* while simultaneously preserving all planned features (which include [FEATURE_INTERNET_TOOLS.md](./02_Feature_Documentation/FEATURE_INTERNET_TOOLS.md) and online package installs). **Resolution applied:** Core LUNA operates 100% offline; Internet Tools remain preserved as strictly **optional, Offline-Lock-gated** capabilities unless the owner explicitly deletes them (`OQ-21`).
2. **AI-Native Computing Environment vs Earlier `DEC-002` Options (`CONFLICT-02`):** Existing `DECISION_LOG.md` (`DEC-002`) marked AI-Native Computing Environment as `FUTURE` / `UNDECIDED`, whereas the consolidated vision adopts it as the target identity (hosting on the OS, with an optional future full desktop shell). **Resolution applied:** Documented the unified direction while preserving phased dashboard/floating-first delivery (`OQ-01`).
3. **Autonomous Execution & Proactive Intelligence vs Confirmation Gates & 16 GB Budget (`CONFLICT-03`):** Autonomous agent/coding behavior must not bypass `T2/T3` human approvals (`DEC-008`/Security) or run continuous background LLM polling on fanless 16 GB hardware. **Resolution applied:** Autonomy operates inside sandboxed `T0/T1` bounds + event-driven triggers, pausing at `T2/T3` approval gates.
4. **6-Phase Implementation Strategy vs 28-Phase Planning Roadmap (`CONFLICT-04`):** Both exist in documentation. **Resolution applied:** 28 phases govern *pre-code planning & readiness*; 6 phases govern *post-approval software delivery*.

---

## 32. Confirmed Decisions

Summarized from [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) (updated 2026-12-18 via [OWNER_DECISION_PACKET.md](./OWNER_DECISION_PACKET.md)):
- **`DEC-001`:** Official name is **LUNA** (formerly MAXX).
- **`DEC-002`:** Staged AI-Native Computing Environment (**Background + Floating + Dashboard** in v1 MVP; Full Desktop Shell `FUTURE`).
- **`DEC-003` / `DEC-004` / `DEC-024`:** 100% local, offline-capable core AI; Internet Tools optional behind **default `Offline Lock = ON`** (`OQ-21`).
- **`DEC-005`:** **Voice-first** interaction with full text and visual hybrid parity.
- **`DEC-006`:** Planning and architecture must precede coding.
- **`DEC-007`:** Evaluate and benchmark existing local Ollama and HF voice models before downloading new/duplicate weights.
- **`DEC-008`:** Radical truthfulness and mandatory post-action verification.
- **`DEC-009`:** Legacy v1 JSON storage and Gemini API rejected for core.
- **`DEC-010` / `DEC-011`:** **1–2 concurrent heavy model limit** on 16 GB RAM; strict `:cloud` Ollama tag exclusion.
- **`DEC-012`–`DEC-015`, `DEC-018`, `DEC-022`:** Initialization Stack & Architecture (**Tauri 2 + React + TS + Tailwind + Rust Core + Python Sidecar + SQLite + FTS5 + Ollama initially via `ModelRuntime` abstraction + UDS/Token IPC + TOML/JSON**).
- **`DEC-017`:** Voice activation default = **Wake-Word (`openWakeWord`) + Push-to-Talk** (opt-in follow-up window).
- **`DEC-019` / `DEC-023`:** 28-Phase Planning Gate + 6-Phase Implementation Strategy.
- **`DEC-020` / `DEC-021`:** **macOS-first** (16 GB baseline + 8 GB degraded); Windows/Linux, Third-Party Plugins, and Gaming Hub refinements deferred (`Phase 6` / `FUTURE`).
- **`DEC-024` / `OQ-22` (Direction Approved):** Replace `PyMuPDF` with **`pypdfium2` + `pdfplumber`** (pending mandatory **transitive license verification before Phase 3**).
- **`DEC-026` (Voice Stack Selections & License Gates):** Primary STT = `Parakeet TDT 0.6B v3 INT8` + Fallback = `Faster-Whisper Base` (`MIT`); Primary TTS = Direct `OmniVoice` (reapable subprocess) + Fallback = macOS `AVSpeechSynthesizer`; `VoiceStudio.app` (`AGPLv3`) excluded; weight redistribution **blocked** pending `CC BY 4.0` (`Parakeet`) & `Boson Higgs Audio 2` (`OmniVoice` tokenizer) license verification.

---

## 33. Proposed Decisions (Pending Empirical Validation)

Strategies approved for validation, awaiting empirical measurement on Apple M5:
- **Final Local Model Routing Roles (`OQ-10`):** `qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest` — **not yet benchmarked**.
- **Voice Model Selections (`OQ-11`, `OQ-12`, `DEC-016`, `DEC-026`):** Owner runtime selections recorded (`Parakeet` + `Faster-Whisper Base` STT; Direct `OmniVoice` + `AVSpeechSynthesizer` TTS) with synthetic SNR & 10x stability passed; real noisy-mic STT, `Silero VAD`, `openWakeWord`, and legal distribution sign-off remain **conditionally gated** ([PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md](./12_Local_Infrastructure/PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md)).
- **Semantic Vector Index & Embedding Model (`OQ-15`):** Ship SQLite FTS5 first; evaluate `sqlite-vec` + compact (< 300 MB) embedding model post-Phase 2.

---

## 34. Unresolved Questions

Remaining open items tracked in [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) (**benchmarks NOT yet executed**):
- **Phase 2 Benchmark Gates:** `OQ-10` (Ollama LLM/VLM benchmarks), `OQ-11` (OmniVoice/VoiceStudio 7 GB RAM & API check), `OQ-12` (STT WER/latency & `.incomplete` HF blob validation).
- **Phase 3 Gates:** `OQ-15` (compact local embedding model & `sqlite-vec`), `OQ-22` (**mandatory transitive license verification** of `pypdfium2` + `pdfplumber`).

---

## 35. Future Scope

Explicitly deferred beyond initial v1 MVP (`FUTURE`):
- **Optional Full Desktop Shell** (intent-driven full workspace UI mode).
- **Windows and Linux Cross-Platform Releases** (after macOS-first stabilization).
- **Full Third-Party Plugin Ecosystem / Marketplace** (signed manifests, WASM/MCP ecosystem).
- **Gaming Hub Advanced Profiles & Overlays** (strictly non-intrusive; never anti-cheat hooks).
- **Optional Hardware Biometric Approval** (Touch ID / Windows Hello for `T3` actions) and optional encrypted cross-device calendar/notes sync.

---

## 36. Final Readiness Assessment

| Readiness Dimension | Current Status | Assessment |
|---|---|---|
| **Documentation & Conceptual Architecture** | **`VERIFIED` / Complete** | All 84 docs (including `MASTER_PLAN.md`, `OWNER_ARCHITECTURE_REVIEW.md`, `OWNER_DECISION_PACKET.md`) are structured, cross-linked, and free of orphans. |
| **Owner Stack, Scope & Security Approvals** | **`CONFIRMED` (2026-12-18)** | Owner approved all recommended defaults in [OWNER_DECISION_PACKET.md](./OWNER_DECISION_PACKET.md) with `Offline Lock = ON` (`OQ-21`). |
| **Transitive PDF License Check (`OQ-22`)** | **`PENDING VERIFICATION`** | `pypdfium2` + `pdfplumber` direction approved; transitive license check required before Phase 3. |
| **Local AI & Voice Benchmarks** | **Not Run (`UNVERIFIED`)** | 5 Ollama + 5 HF voice assets verified on disk; Apple M5 benchmarks (`OQ-10`–`OQ-12`) remain **open and unexecuted**. |
| **Implementation Code & Tests** | **Not Started (`0% Implemented`)** | Zero application code exists in `/Users/krishnandanvar/Documents/LUNA`; no feature is claimed implemented or verified. |

**Overall Verdict:** **Owner Approvals Recorded (`DEC-002`–`DEC-024`); Ready to finalize initialization specs and run read-only Apple M5 benchmarks—full application implementation has NOT started.**

---

## Related Documentation

- [MASTER_INDEX.md](./MASTER_INDEX.md) — Complete navigable index of all 82 files in `LUNA AI Brain`.
- [PROJECT_CONTEXT.md](./PROJECT_CONTEXT.md) — Verified workspace, hardware, and local model inventory.
- [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) — Formal decision registry (`DEC-001`–`DEC-023`).
- [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Unresolved owner decisions (`OQ-01`–`OQ-22`).
- [DEVELOPMENT_ROADMAP.md](./16_Development_Roadmap/DEVELOPMENT_ROADMAP.md) — Proposed 28-phase planning sequence.
- [TECHNOLOGY_STACK_EVALUATION.md](./11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md) — Detailed candidate technology comparisons.
