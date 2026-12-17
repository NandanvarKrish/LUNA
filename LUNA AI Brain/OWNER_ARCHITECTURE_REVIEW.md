# LUNA — OWNER ARCHITECTURE REVIEW (PHASE 28 GATE)

> **Document Role:** Phase 28 Final Architecture Review & Decision Brief for Project Owner Sign-Off  
> **Location:** `LUNA AI Brain/OWNER_ARCHITECTURE_REVIEW.md`  
> **Target Baseline:** macOS on Apple Silicon (**MacBook Air M5, 16 GB Unified Memory, 512 GB SSD**, `macOS 27.0.1`)  
> **Repository State (`VERIFIED`):** `0% Implemented` (`LICENSE`, stub root `README.md`, and `LUNA AI Brain/` documentation only). **Zero benchmarks, builds, or tests have been executed.**  
> **Important Rule:** Recommendations in this document are **`PROPOSED`** and remain **`UNDECIDED`** until explicitly approved by the project owner.

---

## 1. Executive Summary

This Owner Architecture Review evaluates LUNA's proposed technical stack, 17-module runtime architecture, local AI/voice infrastructure, security model, and macOS integration strategy against the authoritative [MASTER_PLAN.md](./MASTER_PLAN.md) and **82-file `LUNA AI Brain`** documentation set.

**Core Architectural Verdict:**
- The proposed hybrid architecture (**Tauri 2 + React/TypeScript/Tailwind + Rust Core + Python AI/ML Sidecar + SQLite/FTS5 + Ollama initially**) is **architecturally sound** for a local-first, offline-capable AI-native computing environment on **16 GB Apple Silicon**.
- **Readiness Verdict:** **NOT YET CLEARED FOR FULL IMPLEMENTATION.** While the conceptual architecture is cohesive, **implementation must remain gated** on:
  1. Explicit owner sign-off on blocking open questions (`OQ-01`, `OQ-03`, `OQ-05`–`OQ-12`, `OQ-20`, `OQ-22`).
  2. Empirical Apple M5 16 GB benchmarks of the **5 existing Ollama models** and **5 cached Hugging Face voice models** (especially resolving **OmniVoice's ~7 GB RAM spike** and **VoiceStudio API availability**).
  3. Resolving the **`PyMuPDF` AGPLv3 vs MIT `LICENSE`** compatibility conflict (`OQ-22`).

---

## 2. Architecture Review Scope

This review covers:
- **Source Truth:** [MASTER_PLAN.md](./MASTER_PLAN.md), [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md), [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md), [DEVELOPMENT_ROADMAP.md](./16_Development_Roadmap/DEVELOPMENT_ROADMAP.md), [TECHNOLOGY_STACK_EVALUATION.md](./11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md), and all subsystem architectures (`03`–`15`, `17`).
- **Scope:** Stack evaluation, 17-module runtime topology, IPC & failure isolation, local LLM/voice reuse on 16 GB M5, zero-trust `T0`–`T3` security, macOS TCC integration, benchmarking plan, and formal Phase 28 approval checklist.
- **Out of Scope:** Writing code, installing packages, pulling models, or silently promoting `PROPOSED` choices to `CONFIRMED`.

---

## 3. Current Proposed Stack

Per [MASTER_PLAN.md](./MASTER_PLAN.md) (`DEC-022`, `PROPOSED` — Subject to Validation):

| Layer | Proposed Initialization Choice | Current Status |
|---|---|---|
| **Desktop Framework** | Tauri 2 | `PROPOSED` (`OQ-05`) |
| **Frontend UI** | React + TypeScript (+ Vite) | `PROPOSED` (`OQ-05`) |
| **UI Styling** | Tailwind CSS | `PROPOSED` (`OQ-05`) |
| **Core Orchestrator & OS Integration** | Rust (Tauri Host) | `PROPOSED` (`OQ-06`) |
| **AI / ML & Voice Engines** | Python Sidecar | `PROPOSED` (`OQ-06`) |
| **Local Database** | SQLite (WAL mode) | `PROPOSED` (`OQ-08`) |
| **Full-Text Search** | SQLite FTS5 | `PROPOSED` (`OQ-08`) |
| **Local AI Runtime** | Ollama initially (behind abstraction) | `PROPOSED` (`OQ-07`) |
| **Communication** | Secure Local IPC | `PROPOSED` (`OQ-06`) |
| **Configuration** | TOML / JSON | `PROPOSED` |
| **Local Storage** | SQLite + LUNA-managed files (+ OS Keychain) | `PROPOSED` |

---

## 4. Component Evaluation

### 4.1 Tauri 2 (Desktop Framework)
- **Responsibility:** Hosts native macOS `WKWebView` windows (floating assistant, dashboard), system tray, global hotkeys, and manages child-process lifecycle.
- **Suitability:** High. Keeping UI shell overhead around ~50–150 MB RAM is vital on a 16 GB unified memory machine running 4B–9B models.
- **Alternatives:** Electron (300–600+ MB idle RAM, Chromium bundle bloat), Native SwiftUI/AppKit (best macOS integration, zero Windows/Linux reuse).
- **Pros / Cons:** (+) Tiny footprint, Rust security boundary, cross-platform future; (–) WebView CSS/scroll quirks vs Chromium, requires careful macOS signing/notarization for TCC persistence.
- **Apple Silicon Performance:** Excellent native `arm64` binary & `WKWebView` Metal compositing.
- **Security & Maintenance:** Strict CSP + typed Tauri commands prevent webview JS from touching filesystem/shell directly.
- **Risks:** Unsigned dev binaries can cause macOS TCC permission resets across rebuilds.
- **Recommendation:** **Approve Tauri 2** (`OQ-05`) with early Apple Developer ID signing/entitlements setup.

### 4.2 React + TypeScript (Frontend UI)
- **Responsibility:** Renders floating assistant pill/palette, dashboard views, streaming token output, diff/approval cards, and settings.
- **Suitability:** High. Mature ecosystem with strong TypeScript schema alignment against Rust/Python IPC payloads.
- **Alternatives:** Svelte 5, SolidJS, native SwiftUI.
- **Pros / Cons:** (+) Huge ecosystem, typed IPC contracts, rapid UI iteration; (–) Requires memoization/throttled updates during high-speed token streaming.
- **Apple Silicon Performance:** Fast in `WKWebView` when streaming updates are batched (e.g., 30–60 Hz UI flush).
- **Security & Maintenance:** Standard React XSS escaping; no `dangerouslySetInnerHTML` on untrusted web/RAG content.
- **Recommendation:** **Approve React + TypeScript** (with Vite + Zustand + Lucide, and reduced-motion-aware animations, `OQ-05`).

### 4.3 Tailwind CSS (UI Styling)
- **Responsibility:** Design tokens, dark/light themes, adaptive/customizable UI layouts, high-contrast accessibility styles.
- **Suitability:** High. Produces tiny purged CSS bundles and makes customizable themes straightforward via CSS variables.
- **Alternatives:** CSS Modules, Panda CSS, Vanilla Extract.
- **Pros / Cons:** (+) Rapid, consistent styling, zero runtime CSS-in-JS overhead; (–) Class verbosity without shared primitive components.
- **Recommendation:** **Approve Tailwind CSS** (`OQ-05`).

### 4.4 Rust Core (Core Orchestrator & OS Integration)
- **Responsibility:** Single trusted Policy Enforcement Point (`T0`–`T3`), event bus, session coordinator, macOS native FFI (`AXUIElement`, TCC checks, hotkeys, tray), system telemetry, plugin sandbox supervisor, and Python sidecar watchdog.
- **Suitability:** Very High. Deterministic memory safety, < 30 MB idle RAM, and zero-overhead concurrency.
- **Alternatives:** Pure Python orchestrator (heavier idle RAM, weaker native macOS FFI/tray), Swift host + Python (zero Windows/Linux reuse).
- **Pros / Cons:** (+) Enforces security outside the AI/Python process, low latency, clean future Windows/Linux portability; (–) Longer compile times, requires clean Rust↔Python IPC contract.
- **Risks:** Orphaned Python child processes if Rust exits abnormally—mitigate via parent-death/pipe-close watchdogs.
- **Recommendation:** **Approve Rust Core** as the trusted security/orchestration host (`OQ-06`).

### 4.5 Python AI / ML Sidecar
- **Responsibility:** Hosts AI agent orchestration, model routing, voice pipeline (`sounddevice`, `Silero VAD`, `openWakeWord`, `DeepFilterNet`, `sherpa-onnx`, `faster-whisper`, `OmniVoice`), vision pre-processing, document parsing, and optional Playwright automation.
- **Suitability:** High. Python is the only practical runtime for LUNA's cached voice/ONNX/audio ecosystem without massive C++/Rust FFI rewrites.
- **Alternatives:** Pure Rust ML (`candle`/`ort`—immature for `OmniVoice`/`DeepFilterNet`/`openWakeWord`), Node/TS sidecar.
- **Pros / Cons:** (+) Direct access to ML/audio libraries; (–) ~150–300 MB bundled runtime size on disk, GIL/async discipline needed so audio capture never blocks on LLM/DB I/O.
- **Recommendation:** **Approve Python AI/ML Sidecar** isolated behind Rust Core (`OQ-06`).

### 4.6 SQLite + FTS5 (Local Database & Search)
- **Responsibility:** Transactional persistence for conversations, long-term memory, RAG chunks, tasks/reminders/notes, automations, undo journal, and append-only audit logs.
- **Suitability:** Very High. Replaces `LEGACY` JSON with ACID WAL-mode storage and native BM25 full-text search in ~5–20 MB RAM.
- **Alternatives:** DuckDB (analytics-oriented), Postgres (heavy external daemon), LanceDB/Qdrant (extra dependency).
- **Pros / Cons:** (+) Zero daemon, single portable file, atomic delete across relational + FTS5 (+ `sqlite-vec` if approved); (–) Single-writer discipline required under WAL.
- **Recommendation:** **Approve SQLite + FTS5** immediately (`OQ-08`), and evaluate `sqlite-vec` alongside a compact embedding model (`OQ-15`).

### 4.7 Ollama Initially (Local AI Runtime)
- **Responsibility:** Loads/unloads quantized local LLMs/VLMs (`qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest`) via `127.0.0.1:11434`.
- **Suitability:** High for initialization. All 5 local models are already present in Ollama (`VERIFIED`), avoiding duplicate multi-GB downloads.
- **Alternatives:** `llama.cpp` embedded (`llama-server`), Apple `MLX` (`mlx-lm` / `mlx-vlm`).
- **Pros / Cons:** (+) Zero duplicate downloads, `keep_alive` unloading, cross-platform; (–) External daemon dependency, `ollama list` includes `:cloud` tags that must be strictly filtered out (`DEC-011`), slightly less Metal memory control than native MLX.
- **Recommendation:** **Approve Ollama initially behind a `ModelRuntime` abstraction interface** (`OQ-07`), allowing future MLX or embedded `llama.cpp` backends without rewriting agent logic.

### 4.8 Secure Local IPC
- **Responsibility:** Typed communication between UI ↔ Rust Core (Tauri commands/events) and Rust Core ↔ Python Sidecar.
- **Suitability:** Mandatory for process isolation.
- **Alternatives:** Unauthenticated `localhost` HTTP (insecure against local browser CSRF/SSR), stdio JSON-RPC, Unix Domain Socket (UDS) with `0600` permissions + per-boot secret token.
- **Recommendation:** **Approve Tauri Typed IPC (UI↔Rust) + Unix Domain Socket (or `127.0.0.1` HTTP/WS with per-boot cryptographic bearer token) for Rust↔Python** (`OQ-06`).

### 4.9 TOML / JSON Configuration
- **Responsibility:** Human-readable static defaults/overrides (`config.toml`), plugin manifests (`luna-plugin.json`), and typed tool/workflow schemas (`JSON`).
- **Suitability:** High. Clean separation between static config (`TOML`) and mutable runtime/memory state (`SQLite`).
- **Recommendation:** **Approve TOML for user/system config + JSON for schemas/manifests**, with clear precedence rules (`SQLite` runtime state never duplicated in `TOML`).

### 4.10 Local Files & SQLite-Managed Storage
- **Responsibility:** Structured Application Support directories (DB backups, rotated logs, plugin dirs, download staging), OS Keychain for secrets, and zero-copy reuse of existing Ollama/HF caches.
- **Suitability:** High. Clean uninstall/backup/privacy governance.
- **Recommendation:** **Approve SQLite + LUNA-managed App Support layout + macOS Keychain**.

---

## 5. Recommended Final Architecture

LUNA should adopt a **Four-Plane Modular Host Architecture**:
1. **Presentation Plane (Tauri 2 WebView):** Floating assistant + Full dashboard + Approval modals (zero direct OS/FS access).
2. **Trusted Control & Security Plane (Rust Core):** Event bus, `T0`–`T3` Policy Enforcement Point, audit log, macOS TCC/AX/hotkey integration, system monitor, and plugin/sidecar supervisor.
3. **Cognitive, Voice & Execution Plane (Python Sidecar):** AI planner/router, voice pipeline, vision/OCR, automation runner, document/file tools, and optional web engine—running as an unprivileged worker whose mutating tool requests must clear Rust's Security PEP.
4. **Local Persistence & Model Plane:** SQLite WAL + FTS5 (+ optional `sqlite-vec`), TOML/JSON config, Keychain, and Ollama (`127.0.0.1` with `:cloud` blocked).

---

## 6. Mermaid Architecture Diagram

```mermaid
flowchart TB
    subgraph UI["1-3. Frontend & UI Layer (Tauri 2: React + TS + Tailwind)"]
        FLOAT["2. Floating Assistant\n(Voice Pill / Quick Palette)"]
        DASH["3. Management Dashboard\n(Chat, Memory, Auto, Monitor, Security)"]
    end

    subgraph RUST["4, 10-17. Rust Core & Trusted Control Plane"]
        CORE["4. Rust Core & Event Bus\n(Session, Tool Router, Watchdog)"]
        SEC["13. Security & Permission System\n(T0-T3 PEP, Path/Arg Guard, Audit)"]
        MAC["11. macOS Integration Layer\n(AXUIElement, AppleScript, TCC, Tray)"]
        MON["16. Logging, Diagnostics & Monitoring\n(16GB RAM Guard, Thermals, JSONL)"]
        PLUG["14. Plugin System Supervisor\n(Manifests, Isolated Subprocesses)"]
        LIFE["17. Startup & Lifecycle Manager\n(Background Mode, Shutdown Cleanup)"]
    end

    subgraph PY["5, 7-10, 12. Python AI / Voice / Specialized Runtime"]
        AI["8. Agent Planning & Execution\n(Plan-Act-Verify, Coding Agent)"]
        VOICE["7. Voice Pipeline\n(sounddevice, VAD, Wake-Word, STT, TTS)"]
        MEM["9. Memory & Knowledge System\n(4-Tier Memory, Hybrid RAG)"]
        AUTO["12. Automation Engine\n(DAG Runner, Schedules, File/Doc Ops)"]
        VIS["Vision & Optional Web\n(ScreenCaptureKit/mss, Playwright)"]
    end

    subgraph DATA["6, 15. Local Model Runtime & Storage"]
        OLLAMA["6. Local Model Runtime\n(Ollama 127.0.0.1 | 1-2 Model Cap)"]
        DB["15. Database & Storage\n(SQLite + FTS5 + TOML/JSON + Keychain)"]
    end

    FLOAT & DASH <-->|Tauri Typed IPC| CORE
    CORE <--> SEC
    SEC --> MAC
    SEC --> PLUG
    CORE <-->|Secure Local IPC\nUDS / Token Auth| AI
    CORE <-->|Secure Local IPC| VOICE
    AI <--> MEM
    AI <--> AUTO
    AI <--> VIS
    AUTO -->|Tool Calls Must Clear PEP| SEC
    VIS -->|Capture Requests Clear PEP| SEC
    AI & VIS <--> OLLAMA
    MON -->|RAM/Thermal Signals| CORE
    MON -->|Unload Triggers| OLLAMA
    CORE & MEM & SEC <--> DB
    LIFE --> CORE
```

---

## 7. Module Responsibilities

| # | Module | Primary Responsibility | Boundary & Failure Isolation |
|---|---|---|---|
| **1** | **Frontend & UI Layer** | Shared React/TS/Tailwind UI components, theme tokens, accessibility | Zero filesystem/shell/DB access; renderer crash reloads cleanly without killing Core |
| **2** | **Floating Assistant** | Always-accessible voice orb, live transcript, quick command palette, inline `T1`–`T3` confirm | Lightweight overlay window; hidden/closed cleanly without stopping background services |
| **3** | **Dashboard** | Full workspace for chats, coding diffs, Memory Inspector, Automations, System Health, Audit | Lazy-loaded heavy views so idle RAM stays minimal |
| **4** | **Rust Core & Orchestration** | Central event bus, tool registry, request lifecycle correlation (`trace_id`), sidecar supervision | Supervises Python worker; restarts crashed sidecar and marks in-flight jobs `FAILED` |
| **5** | **Python AI/ML Runtime** | Dedicated async worker hosting ML, audio, OCR, document, and Playwright libraries | Isolated OS process; OOM or crash cannot corrupt Rust Core or UI state |
| **6** | **Local Model Runtime** | Unified `ModelRuntime` adapter (Ollama initially), `:cloud` filtering, 1–2 model residency cap | Enforces load/unload TTLs and emergency eviction on `MemoryWarn` |
| **7** | **Voice Pipeline** | Audio I/O, noise reduction, wake-word, PTT, Silero VAD, local STT/TTS, < 200 ms barge-in | Dedicated audio thread/ring buffer; mic failure degrades gracefully to text mode |
| **8** | **Agent Planning & Execution** | Intent triage, model routing, bounded tool schemas, Plan-Act-Verify, autonomous coding | Holds zero direct OS privileges; strictly outputs typed tool proposals |
| **9** | **Memory & Knowledge System** | Working context, session compaction, long-term facts with provenance, hybrid FTS5 + RAG | Incognito isolation; embedding failure falls back cleanly to SQLite FTS5 |
| **10** | **Tool Execution Framework** | Typed tool contracts, schema validation, `verifier_fn` post-condition probes, undo journal | Every mutating tool is wrapped in pre-check + post-verification |
| **11** | **macOS Integration Layer** | `AXUIElement`, `AppleScript/JXA`, `CGEvent`, `ScreenCaptureKit`, `CoreAudio`, TCC probes, `brew` | Detects missing TCC cleanly; never fakes clicks on Secure Input/TCC dialogs |
| **12** | **Automation Engine** | NL-to-DAG compiler, cron/FSEvents triggers, crash checkpoints, approval suspension | Yields AI steps during foreground voice/RAM pressure; caps loop iterations |
| **13** | **Security & Permission System** | Deterministic `T0`–`T3` PEP, path canonicalizer, `argv`-only guard, Keychain, `audit_log` | Fail-closed on error/timeout; immutable to AI tools and plugins |
| **14** | **Plugin System** | Static manifest discovery, capability consent, out-of-process sandboxed IPC | Crashed/hanging plugin killed by timeout without affecting Core |
| **15** | **Database & Storage** | SQLite WAL, FTS5, migrations + backups, TOML/JSON config, App Support dirs | Pre-migration auto-backup; WAL protects against power-loss corruption |
| **16** | **Logging, Diagnostics & Monitoring** | CPU/RAM/swap/battery/SSD telemetry, 100 MB rotated JSONL logs, zero remote telemetry | Redacts transcripts/file contents/secrets from debug logs |
| **17** | **Startup & Background Lifecycle** | Configurable login/tray startup, sidecar launch order, clean quit (restore volume, release keys) | Ensures zero orphaned Python processes or stuck modifier keys on exit |

---

## 8. Communication and IPC Design

1. **UI ↔ Rust Core:** Native Tauri 2 typed `invoke()` commands + event emitter streams (token deltas, mic/capture badges, approval prompts).
2. **Rust Core ↔ Python Sidecar:** **Unix Domain Socket (UDS)** inside user-private App Support (`chmod 0700`)—or `127.0.0.1` WebSocket/HTTP with a **per-boot 256-bit cryptographic bearer token** passed via stdin/env—carrying typed JSON-RPC / streaming frames.
3. **Python Sidecar ↔ Ollama:** Localhost-only `127.0.0.1:11434` with explicit `:cloud` tag rejection.
4. **Failure Isolation:** Every cross-process call enforces connect/read timeouts and carries `{trace_id, status, error_code, recoverable}`. If Python crashes mid-stream, Rust Core immediately emits `STREAM_INTERRUPTED` to UI and cleans up pending locks.

---

## 9. Local AI Model Strategy

### 9.1 Reuse of Existing Verified Models (Zero New Downloads)
| Model | Size | Recommended Primary Role (`PROPOSED`) | Residency Rule on 16 GB M5 |
|---|---:|---|---|
| **`qwen3.5:9b`** | 7.6 GB | Complex reasoning, multi-step planning, synthesis | **Solo heavy slot** (unload other LLMs/VLMs) |
| **`qwen3:8b`** | 5.2 GB | Fast general Q&A, summaries, lighter fallback | May share briefly with lightweight STT only |
| **`qwen2.5-coder:7b`** | 4.7 GB | Autonomous coding, debugging, workflow/script help | Preferred over `9b` for code tasks |
| **`qwen3-vl:4b`** | 3.3 GB | Screen VQA, chart/UI understanding, Tier 3 grounding | Sequential swap with `9b`; unload after VQA |
| **`glm-ocr:latest`** | 2.7 GB | Terminal error OCR, scanned PDFs, structured text | Lightweight OCR slot; preferred over `qwen3-vl` for pure text |

### 9.2 Routing & Context Strategy
- **Deterministic Fast-Path First:** Media controls, reminders, system metrics, and simple file queries bypass LLMs entirely (< 200 ms).
- **Context Length Discipline:** Cap default prompt windows to **4k–8k tokens** on 16 GB RAM to avoid multi-GB KV-cache bloat.
- **No `:cloud` Tags:** Filter out all 7 `:cloud` Ollama entries (`DEC-011`).

---

## 10. Voice Architecture

### 10.1 Recommended Efficient Pipeline (`PROPOSED` — Reusing Cached Assets)
1. **Capture & Playback:** `sounddevice` (16 kHz mono PCM ring buffer) + macOS CoreAudio/AEC awareness.
2. **Activation:** **Push-to-Talk (PTT)** always active + optional **Wake-Word (`openWakeWord`)** (`OQ-13`); avoid unbounded always-on continuous transcription by default to save M5 battery/CPU.
3. **VAD & Denoise:** `Silero VAD` for endpointing + `< 200 ms` barge-in; `DeepFilterNet` optional/post-trigger to minimize idle CPU.
4. **STT (Existing HF Cache):** Benchmark **`Parakeet TDT 0.6B v3 INT8`** (660 MB ONNX) as primary low-RAM fast STT, **`Faster-Whisper Base`** (141 MB) as battery-saver fallback, and **`Faster-Whisper Large V3 Turbo`** (1.5 GB) for heavy multilingual/jargon mode (`OQ-12`). Validate/clean stale `.incomplete` blobs first.
5. **TTS & OmniVoice RAM Strategy (`OQ-11`):**
   - **Critical Constraint:** `OmniVoice` (3.1 GB on disk) spikes to **~7 GB RAM during generation** via VoiceStudio, and VoiceStudio's programmatic API is **unverified**.
   - **Recommended Architecture:** Test direct `k2-fsa/OmniVoice` Python inference first. On 16 GB RAM, enforce **sequential LLM-unload/park before heavy OmniVoice synthesis** *or* adopt a **two-tier TTS strategy** (fast < 300 MB local TTS for brief confirmations + OmniVoice for long-form spoken responses).

---

## 11. Memory and Data Architecture

- **Storage Engine:** Single-file **SQLite (WAL mode)** + **FTS5** (`PROPOSED`, `OQ-08`), eliminating `LEGACY` JSON storage.
- **4-Tier Memory:** (1) Volatile working context, (2) SQLite session history + rolling compaction (excluded in Incognito), (3) Provenance-tracked long-term facts, (4) Incremental hash-checked RAG index.
- **Embedding Gap (`OQ-15`):** Ship SQLite FTS5 lexical search as baseline; benchmark one compact (< 300 MB) local embedding model + `sqlite-vec` only after owner approval so zero unapproved weights are downloaded.
- **PDF License Flag (`OQ-22`):** Replace `PyMuPDF` (AGPLv3) with permissive `pypdfium2` + `pdfplumber` unless owner explicitly approves AGPL/commercial licensing.

---

## 12. Agent and Tool Execution Architecture

- **Bounded Tool Surface:** Inject only 8–15 intent-relevant tool schemas per turn for reliable 4B–9B JSON calling.
- **Plan-Act-Verify Loop:** `Planning` → `ToolProposed` → `SecurityCheck` → (`AwaitingApproval`) → `Executing` → `Verifying` (`verifier_fn` inspects disk/OS state).
- **Autonomous Coding Agent:** Scoped strictly to user-authorized repository paths, presenting diffs before applying destructive refactors, and running local test commands only with confirmation/policy clearance.
- **Truthfulness Guarantee:** Hard constraint forbidding "Done!" claims when `verifier_fn` fails, times out, or returns `unverified`.

---

## 13. Security Architecture

- **Zero-Trust `T0`–`T3` Model:**
  - `T0` Read-only within authorized paths/scopes (auto-allow).
  - `T1` Reversible workspace writes with undo journal (single-item auto-allow; batch requires diff preview).
  - `T2` OS UI control, app launch, workflows, optional web fetch (scoped/session approval).
  - `T3` Permanent delete (`unlink`), `brew install/uninstall`, force-quit, bulk memory wipe (**mandatory explicit physical/UI confirmation—never voice-only**).
- **Sandboxing & IPC Auth:** Renderer has zero OS access; Python sidecar communicates over private UDS/token-authenticated IPC; plugins run out-of-process with manifest-scoped capabilities.
- **Secret Storage:** macOS Keychain (`Security.framework`) only—never SQLite or TOML.
- **Prompt Injection & Proactive Limits:** Untrusted web/PDF/OCR text tagged as data; proactive monitors use deterministic OS triggers (zero unprompted background `T2`/`T3` execution).
- **Audit Log:** Append-only SQLite `audit_log` immutable to AI/plugins.

---

## 14. macOS Integration

- **APIs:** `AXUIElement` (Accessibility Tree), `AppleScript/JXA` (`osascript`), `NSWorkspace`, `CGEvent`, `ScreenCaptureKit` (preferred over `mss` on macOS for window-exclusion privacy), `CoreAudio`, and `brew --json=v2`.
- **TCC Hygiene:** App must request Microphone, Accessibility, Screen Recording, Automation, and Folder permissions cleanly; missing TCC returns actionable guidance without silent failure.
- **Signing & Notarization:** Required before distributing `.dmg` so macOS TCC grants persist across updates.
- **Honest Limits:** Secure Event Input (password fields), TCC/security dialogs, and custom Metal/game canvases cannot be controlled via `AXUIElement` or synthetic input.

---

## 15. Performance Strategy

On **Apple M5 (16 GB unified memory, fanless chassis, 512 GB SSD)**:
- **Memory Budget:** Reserve ~4 GB for macOS + ~3–5 GB for user apps + ~0.4 GB for LUNA Core/UI = **~6.5–9.5 GB AI headroom**.
- **Strict 1–2 Model Residency Cap:** Never co-load `qwen3.5:9b` (7.6 GB) with `OmniVoice` (~7 GB) or `qwen3-vl:4b` (3.3 GB).
- **Idle Footprint:** Unload LLMs after 3–5 min idle (`keep_alive`); target < 250 MB idle LUNA RAM.
- **Thermal & Battery Care:** Throttle background RAG indexing/summarization on battery or thermal pressure; use event hooks instead of continuous polling.
- **Emergency Eviction:** `MemoryWarn` / `MemoryCritical` immediately evicts resident models and pauses background automations.

---

## 16. Benchmarking Plan (Not Yet Executed — Required Before Phase 2 Lock-In)

All measurements below remain **unperformed (`UNVERIFIED`)** and must be executed on the owner's **MacBook Air M5 (16 GB)** without downloading new models:

| Benchmark Track | Assets Tested | Metrics to Record | Decision Unlocked |
|---|---|---|---|
| **1. LLM Reasoning & Tool Calling** | `qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b` | TTFT, tok/s, JSON tool-call accuracy (30-prompt suite), anti-hallucination score, peak RSS/GPU RAM, cold-swap time | `OQ-10` (Model routing table) |
| **2. Vision & OCR** | `glm-ocr:latest`, `qwen3-vl:4b` | Character error rate (terminal/PDF), VQA/UI grounding accuracy, peak RAM, swap impact after `9b` | `OQ-10` (Vision routing) |
| **3. Runtime Overhead** | Ollama (installed) vs MLX / `llama.cpp` (optional eval) | Warm tok/s, idle daemon RAM, `keep_alive=0` unload speed | `OQ-07` (Runtime confirmation) |
| **4. STT & Audio Pre-Proc** | `Parakeet TDT 0.6B INT8`, `Faster-Whisper Large V3 Turbo`, `Base`, `Whisper Tiny`, `Silero VAD`, `openWakeWord` | Snapshot integrity check, WER (clean/noisy/jargon), RTF, peak RAM, 30-min idle CPU % | `OQ-12`, `OQ-13` |
| **5. TTS & OmniVoice RAM** | `k2-fsa/OmniVoice` direct vs VoiceStudio | Headless API check, TTFA, peak generation RAM, idle release, coexistence with `qwen3:8b` / `9b` | `OQ-11` (TTS architecture) |

---

## 17. Architecture Decision Recommendations

### 17.1 Confirmed Decisions (`CONFIRMED` / `ACCEPTED DIRECTION` — Do Not Alter)
- `DEC-001` Name = **LUNA** (formerly MAXX)
- `DEC-003` Desktop app, 100% local/offline core AI, zero mandatory cloud
- `DEC-004` Internet access strictly optional
- `DEC-005` Voice-first + hybrid text/visual UI parity
- `DEC-006` Planning & architecture before code
- `DEC-007` Benchmark existing local models before downloading new ones
- `DEC-008` Radical truthfulness & post-action verification
- `DEC-009` Legacy v1 JSON & Gemini API rejected for core
- `DEC-021` **macOS-first** target with future Windows/Linux expansion

### 17.2 Recommended Decisions for Owner Approval (`PROPOSED` / `UNDECIDED`)

| ID | Issue | Viable Options | Recommended Option & Reasoning | Owner Approval Needed? |
|---|---|---|---|---|
| **OQ-01 / DEC-002** | v1 staging of AI-Native Environment | (A) Floating + Dashboard first (Operating Layer stepping-stone); (B) Full Desktop Shell in v1 | **Option A:** Ship Background + Floating + Dashboard first; defer Full Desktop Shell to `FUTURE` to bound v1 complexity | **Yes** |
| **OQ-03** | Strict MVP feature cutline | (A) Tier 0–1 Core first (6-phase plan); (B) All 15 features at once | **Option A:** Follow the 6-phase incremental strategy | **Yes** |
| **OQ-05 / DEC-013** | Desktop shell & UI stack | Tauri 2 + React/TS/Tailwind vs Electron vs SwiftUI | **Tauri 2 + React + TS + Tailwind** — best 16 GB RAM efficiency with cross-platform future | **Yes** |
| **OQ-06 / DEC-014** | Backend split & IPC | Rust + Python sidecar (UDS/token IPC) vs Pure Rust vs Pure Python | **Rust Core + Python Sidecar via UDS/token IPC** — combines Rust safety/macOS FFI with Python ML/voice ecosystem | **Yes** |
| **OQ-07 / DEC-012** | Local AI runtime | Ollama vs `llama.cpp` vs Apple `MLX` | **Ollama initially behind `ModelRuntime` abstraction** — zero duplicate downloads now; swappable later | **Yes** |
| **OQ-08 / DEC-015** | Local DB & vector index | SQLite + FTS5 + `sqlite-vec` vs FTS5-only first vs LanceDB/Qdrant | **SQLite + FTS5 immediately; add `sqlite-vec` after `OQ-15` embedding benchmark** | **Yes** |
| **OQ-09 / DEC-018** | Modular subsystem architecture | Adopt 17-module / 16-subsystem separation vs monolith | **Adopt modular architecture** — enforces security PEP & failure isolation | **Yes** |
| **OQ-10** | Final Ollama model routing | Keep all 5 vs prune redundant after benchmark | **Benchmark all 5 on M5 first; assign roles per Section 9** | **Yes** (post-benchmark) |
| **OQ-11 / DEC-016** | OmniVoice / VoiceStudio integration | Direct `OmniVoice` vs VoiceStudio IPC vs Two-Tier TTS | **Test direct `OmniVoice`; use Two-Tier TTS or sequential LLM unload on 16 GB RAM** | **Yes** (post-benchmark) |
| **OQ-12** | Default STT engine | `Parakeet TDT INT8` vs `Faster-Whisper Base/Turbo` | **`Parakeet TDT 0.6B v3 INT8` primary + `Faster-Whisper` fallback** (pending WER benchmark) | **Yes** (post-benchmark) |
| **OQ-13 / DEC-017** | Voice activation default | Wake-word + PTT vs PTT-only vs Continuous listening | **Wake-word (`openWakeWord`) + PTT** (continuous listening opt-in follow-up window only) | **Yes** |
| **OQ-14 / DEC-011** | Ollama `:cloud` tags | Strict block vs opt-in | **Strict exclusion from LUNA core routing** | **Yes** |
| **OQ-15** | Embedding model gap | FTS5-only first vs download compact (< 300 MB) embedding model | **Ship FTS5 first; approve 1 compact embedding model after Phase 2** | **Yes** |
| **OQ-16** | Minimum user hardware spec | 16 GB RAM minimum vs 8 GB graceful degradation | **16 GB recommended baseline; 8 GB supported via 3B–4B degraded profile** | **Yes** |
| **OQ-17** | Default confirmation granularity | Confirm `T2`/`T3` always vs session trust for `T1`/`T2` | **Auto-allow `T0` & single `T1` in workspace; confirm `T2` session-scoped & `T3` always** | **Yes** |
| **OQ-18** | Screen privacy blacklist | Auto-block password managers/incognito/banking vs manual | **Auto-block password managers, Keychain, & private/incognito windows by default** | **Yes** |
| **OQ-19** | Plugin system timing & sandbox | Defer to Phase 6 (out-of-process JSON-RPC/MCP or WASM) vs v1 | **Defer third-party plugins to Phase 6** | **Yes** |
| **OQ-20 / DEC-019 / DEC-023** | Roadmaps approval | Approve 28-phase planning gate + 6-phase implementation plan | **Approve both as complementary planning & delivery gates** | **Yes** |
| **OQ-21** | Internet Tools default state | Default `Offline Lock ON` vs optional enabled | **Default `Offline Lock` configurable; core 100% offline, web tools strictly on explicit user request** | **Yes** |
| **OQ-22** | `PyMuPDF` AGPLv3 vs MIT `LICENSE` | Replace with `pypdfium2` + `pdfplumber` vs commercial/AGPL | **Use permissive `pypdfium2` + `pdfplumber`** to keep MIT licensing clean | **Yes** |

### 17.3 Future Architectural Considerations (`FUTURE`)
- Optional full desktop shell mode, Windows & Linux OS adapters, third-party signed plugin marketplace, Gaming Hub overlays, and Touch ID biometric `T3` confirmation.

---

## 18. Blocking Open Questions

Implementation of Phase 1–6 **cannot begin** until these critical blockers are resolved:
1. **`OQ-05`, `OQ-06`, `OQ-07`, `OQ-08`, `OQ-09`:** Formal owner approval of the Tauri 2 + React/TS/Tailwind + Rust + Python + SQLite/FTS5 + Ollama initialization stack and modular architecture.
2. **`OQ-01`, `OQ-03`, `OQ-20`:** Owner confirmation of v1 MVP staging (floating + dashboard first) and the 6-phase delivery roadmap.
3. **`OQ-22`:** Decision on `PyMuPDF` AGPLv3 vs permissive PDF libraries (`pypdfium2`/`pdfplumber`).
4. **`OQ-10`, `OQ-11`, `OQ-12` (Phase 2 Gate):** Empirical Apple M5 benchmarks for the 5 Ollama models, HF voice cache integrity, and VoiceStudio/OmniVoice 7 GB RAM mitigation.

*(Non-blocking for Phase 1 Foundation start, but required before respective later phases: `OQ-02`, `OQ-04`, `OQ-13`–`OQ-19`, `OQ-21`.)*

---

## 19. Implementation Readiness Assessment

| Criterion | Status | Notes |
|---|---|---|
| **Documentation & Architecture Completeness** | `VERIFIED` | 84 interconnected documents including `MASTER_PLAN.md`, this review, and `OWNER_DECISION_PACKET.md` |
| **Security & Truthfulness Design** | `VERIFIED` (Design) | `T0`–`T3` PEP, audit log, and post-action verification fully specified |
| **Owner Stack & Scope Sign-Off** | **`CONFIRMED` (2026-12-18)** | All recommended defaults + `Offline Lock = ON` approved in [OWNER_DECISION_PACKET.md](./OWNER_DECISION_PACKET.md) |
| **Local AI & Voice Empirical Benchmarks** | **Not Run (`UNVERIFIED`)** | Required on Apple M5 16 GB before Phase 2 voice/AI lock-in (`OQ-10`–`OQ-12`) |
| **Licensing Check (`pypdfium2` + `pdfplumber`)** | **Pending Transitive Check (`OQ-22`)** | Replacement of `PyMuPDF` approved; transitive license check required before Phase 3 |
| **Application Code State** | **`0% Implemented`** | Clean greenfield repository |

**Final Verdict:** **Owner architectural approvals recorded (2026-12-18). Ready to finalize Phase 1 initialization specs and execute the read-only Apple M5 benchmark spike; full application implementation has NOT begun.**

---

## 20. Owner Approval Checklist

The project owner should review and explicitly approve/modify each item below before any code is written:

- [x] **1. Architecture & Staging (`OQ-01`, `OQ-03`, `OQ-09`):** Approved 2026-12-18 (`DEC-002`, `DEC-018`).
- [x] **2. Initialization Stack (`OQ-05`–`OQ-08`, `DEC-022`):** Approved 2026-12-18 (`DEC-012`–`DEC-015`, `DEC-022`).
- [x] **3. Roadmap (`OQ-20`, `DEC-023`):** Approved 2026-12-18 (`DEC-019`, `DEC-023`).
- [x] **4. Licensing (`OQ-22`):** Approved replacing `PyMuPDF` with `pypdfium2` + `pdfplumber` 2026-12-18 (`DEC-024`; **transitive license check still required before Phase 3**).
- [x] **5. Local AI & Voice Policy (`OQ-11`, `OQ-13`, `OQ-14`, `OQ-15`):** Approved 2026-12-18 (`DEC-010`, `DEC-011`, `DEC-016`, `DEC-017`; **Apple M5 benchmarks still pending**).
- [x] **6. Security & Offline Defaults (`OQ-17`, `OQ-18`, `OQ-21`):** Approved 2026-12-18 with **`Offline Lock = ON` default** (`DEC-024`).
- [x] **7. Hardware Target (`OQ-16`):** Approved 16 GB baseline + 8 GB degraded profile 2026-12-18 (`DEC-021`).
- [ ] **8. Full Implementation Gate:** Finalize initialization requirements and complete M5 benchmarks (`OQ-10`–`OQ-12`) + transitive PDF license check (`OQ-22`) before starting full implementation.

---

## Related Documentation

- [MASTER_PLAN.md](./MASTER_PLAN.md) — Consolidated 36-section master blueprint.
- [OWNER_DECISION_PACKET.md](./OWNER_DECISION_PACKET.md) — Concise 5-group owner decision packet for resolving blockers.
- [MASTER_INDEX.md](./MASTER_INDEX.md) — Complete directory of all 84 documents.
- [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) — Formal decision registry.
- [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) — All unresolved questions (`OQ-01`–`OQ-22`).
- [TECHNOLOGY_STACK_EVALUATION.md](./11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md) — Detailed candidate comparisons.
- [RESOURCE_MANAGEMENT.md](./12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — 16 GB Apple M5 memory budget.
- [MODEL_BENCHMARKING_AND_EVALUATION.md](./12_Local_Infrastructure/MODEL_BENCHMARKING_AND_EVALUATION.md) — Benchmark methodology.
- [PHASES_21_TO_28_SECURITY_STACK_REVIEW.md](./16_Development_Roadmap/PHASES_21_TO_28_SECURITY_STACK_REVIEW.md) — Phase 28 review gate definition.
