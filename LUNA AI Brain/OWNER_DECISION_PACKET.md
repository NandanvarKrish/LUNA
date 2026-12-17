# LUNA — OWNER DECISION PACKET

> **Purpose:** Concise executive decision packet to resolve LUNA's open architectural, scope, licensing, security, and local AI/voice blockers before implementation begins.  
> **Location:** `LUNA AI Brain/OWNER_DECISION_PACKET.md`  
> **Status:** `OWNER APPROVED` (2026-12-18) — All recommended defaults approved; `OQ-21` Offline Lock default = **`ON`**.  
> **Remaining Open Gates (Do Not Bypass):** Apple M5 model & voice benchmarks (`OQ-10`, `OQ-11`, `OQ-12`, `OQ-15` — **NOT YET EXECUTED**) and transitive PDF parser license verification (`OQ-22`, required before Phase 3). Full application implementation has **not** started.  
> **Source Truth:** [MASTER_PLAN.md](./MASTER_PLAN.md), [OWNER_ARCHITECTURE_REVIEW.md](./OWNER_ARCHITECTURE_REVIEW.md), [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md), [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md)

---

## How to Use This Packet

Decisions are consolidated into **5 review groups** using existing `OQ-*` and `DEC-*` IDs. You can reply simply with **"Approve all recommended defaults"** or override individual items using the **Owner Response** boxes.

### Baseline Already Confirmed (No Decision Needed)
- `DEC-001` Project name: **LUNA** (formerly MAXX); `DEC-009` Legacy v1 JSON + Gemini rejected for core.
- `DEC-003` / `DEC-004` Desktop app with **100% local, offline-capable core AI**; internet strictly optional.
- `DEC-005` **Voice-first** with full text and visual hybrid parity.
- `DEC-006` / `DEC-007` / `DEC-008` Plan before coding; benchmark existing local models first; never falsely claim unverified completion.
- `DEC-021` **macOS-first** target (Apple M5, 16 GB RAM, 512 GB SSD baseline), with future Windows/Linux expansion.

---

## Group 1: Technical Stack Approval (`OQ-05`–`OQ-09` | `DEC-012`–`DEC-015`, `DEC-018`, `DEC-022`)

**Group Summary:** Approve the initialization stack and modular boundaries so Phase 1 Foundation can be scaffolded.
- **Recommended Choice:** **Tauri 2 + React + TypeScript + Tailwind CSS + Rust Core + Python AI/ML Sidecar + SQLite + FTS5 + Ollama (via swappable `ModelRuntime`) + UDS/Token Local IPC + TOML/JSON**.
- **Alternative Choices:** Electron shell; Native SwiftUI-only; Pure Rust backend; `llama.cpp` or `MLX` from day one; LanceDB/DuckDB.
- **Approval Status:** `PROPOSED` / `UNDECIDED` (Awaiting Owner Sign-Off)

| ID / Ref | Exact Question | Recommended Default | Alternatives | Concise Pros / Cons | Technical / Product Consequences | Blocks |
|---|---|---|---|---|---|---|
| **1A** (`OQ-05`, `DEC-013`) | Approve **Tauri 2 + React + TypeScript + Tailwind CSS** for the desktop UI shell? | **Tauri 2 + React + TS + Tailwind** (+ Vite) | Electron; Native SwiftUI | **(+)** ~50–150 MB RAM vs 300–600 MB Electron; cross-platform UI reuse.<br>**(–)** WKWebView quirks; requires macOS signing for TCC. | Preserves 16 GB RAM for local models; SwiftUI would lock out future Win/Linux UI reuse. | **Phase 1** |
| **1B** (`OQ-06`, `OQ-09`, `DEC-014`, `DEC-018`) | Approve **Rust Core + Python AI/ML Sidecar** communicating via **UDS / token-authenticated local IPC**? | **Rust Core + Python Sidecar + UDS/Token IPC** | Pure Rust; Pure Python | **(+)** Rust enforces security/OS FFI cleanly; Python accesses cached voice/ML libs.<br>**(–)** Bundled Python adds ~150–300 MB disk; needs watchdog. | Isolates crashes and enforces security outside the AI process. | **Phase 1** |
| **1C** (`OQ-08`, `DEC-015`) | Approve **SQLite (WAL) + FTS5** for local DB/search, and **TOML/JSON** for static config/manifests? | **SQLite + FTS5 + TOML/JSON** (`sqlite-vec` evaluated post-Phase 1) | DuckDB; LanceDB; Qdrant | **(+)** Single ACID file, tiny RAM, instant BM25 search, clean static vs runtime split.<br>**(–)** Requires WAL single-writer discipline. | Replaces legacy JSON safely; keeps disk/RAM footprint minimal. | **Phase 1** |
| **1D** (`OQ-07`, `DEC-012`) | Approve **Ollama initially** behind a swappable **`ModelRuntime` abstraction**? | **Ollama initially + `ModelRuntime` interface** | Direct `llama.cpp`; Apple `MLX` only | **(+)** Zero duplicate downloads (5 models already in Ollama).<br>**(–)** External daemon; slightly less Metal tuning than MLX. | Enables immediate reuse now while allowing MLX/`llama.cpp` later without rewrites. | **Phase 2** |

**Owner Response (Group 1):** `[x] Approve All Recommended (1A–1D)` (`CONFIRMED` 2026-12-18)

---

## Group 2: Product MVP, Hardware Target & Roadmap (`OQ-01`–`OQ-04`, `OQ-16`, `OQ-19`, `OQ-20` | `DEC-002`, `DEC-019`, `DEC-020`, `DEC-023`)

**Group Summary:** Confirm staged v1 MVP scope, hardware baseline, deferred `FUTURE` items, and the 6-phase implementation roadmap.
- **Recommended Choice:** Staged v1 (**Background environment + Floating assistant + Management dashboard**, progressive core agent), deferring **Full Desktop Shell**, **Windows/Linux**, and **Third-Party Plugins**; approve the **6-phase implementation roadmap** (post-Phase 28 gate) and **16 GB baseline / 8 GB degraded** support.
- **Alternative Choices:** Build Full Desktop Shell in v1; simultaneous 3-OS MVP; ship third-party plugins in v1; require 16 GB minimum with no 8 GB fallback.
- **Approval Status:** `PROPOSED` / `UNDECIDED`

| ID / Ref | Exact Question | Recommended Default | Alternatives | Concise Pros / Cons | Technical / Product Consequences | Blocks |
|---|---|---|---|---|---|---|
| **2A** (`OQ-01`, `OQ-03`, `DEC-002`) | Approve staged MVP (**Background + Floating + Dashboard** + progressive core agent) and defer **Full Desktop Shell** to `FUTURE`? | **Staged MVP; Full Shell `FUTURE`** | Full Desktop Shell in v1 | **(+)** Ships reliable core faster on 16 GB M5.<br>**(–)** Full desktop shell arrives post-v1. | Keeps Phase 1–5 focused on rock-solid agent, voice, OS control, and memory. | **Phase 1** |
| **2B** (`OQ-19`, `DEC-020`, `DEC-021`) | Confirm deferring **Windows/Linux** and **Third-Party Plugin Ecosystem** (and Gaming Hub refinements) to **Phase 6 / `FUTURE`**? | **Defer Win/Linux & Plugins to Phase 6 / `FUTURE`** | Simultaneous Win/Linux; v1 Plugin SDK | **(+)** Avoids premature cross-OS/sandbox complexity.<br>**(–)** macOS-only initially; built-in tools only in v1. | Aligns engineering with verified M5 macOS hardware. | **Phase 1** |
| **2C** (`OQ-20`, `DEC-019`, `DEC-023`) | Approve the **6-Phase Implementation Strategy** (`Foundation` → `Local AI & Voice` → `Core Agent` → `OS Intelligence` → `Productivity & Specialized Engines` → `Full Environment`)? | **Approve 6-Phase Strategy** (following Phase 28 gate) | Merge/reorder phases | **(+)** Clean vertical milestones with explicit exit criteria.<br>**(–)** Full environment spans 6 phases. | Sets exact build order for engineers and AI coding agents. | **Phase 1** |
| **2D** (`OQ-02`, `OQ-04`, `OQ-16`) | Confirm **16 GB baseline + 8 GB degraded profile**, primary launch persona, and discard/archive status of missing legacy MAXX/v1 files? | **16 GB baseline + 8 GB degraded; Developer/Power User persona; fresh greenfield** | 16 GB hard minimum; reference external v1 archive | **(+)** Broadens future compatibility without blocking M5 dev.<br>**(–)** Requires testing 3B–4B fallback profile later. | Prevents OOM on smaller Macs; clarifies no missing legacy files are needed. | **Phase 1** (`OQ-16`) / **Phase 2** (`OQ-02`) |

**Owner Response (Group 2):** `[x] Approve All Recommended (2A–2D)` (`CONFIRMED` 2026-12-18)

---

## Group 3: PDF Licensing (`OQ-22`)

**Group Summary:** Resolve license conflict between `PyMuPDF` (AGPLv3) and LUNA's MIT `LICENSE`.
- **Recommended Choice:** Replace `PyMuPDF` with **`pypdfium2` + `pdfplumber`** (permissive Apache/BSD/MIT licenses), subject to final license verification of exact package versions and transitive dependencies prior to Phase 3 integration.
- **Alternative Choices:** Keep `PyMuPDF` (requires relicensing LUNA to AGPLv3 or purchasing commercial Artifex license); use `pypdf` only (weaker layout/table extraction).
- **Approval Status:** `PROPOSED` / `UNDECIDED`

| ID / Ref | Exact Question | Recommended Default | Alternatives | Concise Pros / Cons | Technical / Product Consequences | Blocks |
|---|---|---|---|---|---|---|
| **3A** (`OQ-22`) | Replace `PyMuPDF` with **`pypdfium2` + `pdfplumber`** for PDF text/table/page rendering? | **`pypdfium2` + `pdfplumber`** (pending final transitive license check) | `PyMuPDF` (AGPL/commercial); `pypdf` only | **(+)** Compatible with MIT `LICENSE`; solid rendering (`pdfium`) & tables (`pdfplumber`).<br>**(–)** Two libraries instead of one. | Eliminates AGPLv3 legal exposure for MIT distribution; final dep check required before Phase 3. | **Phase 3** (File/RAG PDF code) |

**Owner Response (Group 3):** `[x] Approve Recommended (3A)` (`CONFIRMED` 2026-12-18 — **transitive license check required before Phase 3**)

---

## Group 4: Security, Privacy, and Autonomy (`OQ-14`, `OQ-17`, `OQ-18`, `OQ-21` | `DEC-003`, `DEC-004`, `DEC-008`, `DEC-011`)

**Group Summary:** Approve operational permission tiers and privacy defaults.  
*(Note: Offline/local-first core [`DEC-003`], optional internet [`DEC-004`], and truthful verification [`DEC-008`] are already `CONFIRMED`; the items below are `PROPOSED` policy defaults.)*

- **Recommended Choice:** `T0` auto-allowed; `T1` auto-allowed within approved workspace (batch diff preview); `T2` explicit user confirmation (session-scoped option); `T3` strong/physical UI confirmation; automatic screen capture privacy exclusions; strict `:cloud` Ollama exclusion; Offline core with **Offline-Lock-gated optional Internet Tools**.
- **Alternative Choices:** Confirm every `T1` write manually; allow voice-only `T3` confirmation; remove Internet Tools entirely vs enable by default; allow `:cloud` tags as opt-in.
- **Approval Status:** `PROPOSED` / `UNDECIDED` (Policy defaults) | `CONFIRMED` (Core invariants)

| ID / Ref | Exact Question | Recommended Default | Alternatives | Concise Pros / Cons | Technical / Product Consequences | Blocks |
|---|---|---|---|---|---|---|
| **4A** (`OQ-17`) | Approve `T0`–`T3` autonomy policy (**`T0` auto**, **`T1` auto in approved workspace**, **`T2` explicit confirm**, **`T3` strong/physical confirm**)? | **Recommended `T0`–`T3` policy** | Prompt on all `T1`; voice-only `T3` | **(+)** Balances fast autonomy with zero silent destructive/system changes.<br>**(–)** `T2`/`T3` pauses interactive flows. | Prevents prompt injection or voice replay from deleting files or installing packages. | **Phase 1** (PEP policy) |
| **4B** (`OQ-18`) | Enable **automatic screen capture privacy exclusions** (password managers, Keychain, private/incognito windows)? | **Auto-exclude sensitive apps/windows by default** | Manual user blacklist only | **(+)** Prevents accidental credential capture.<br>**(–)** Blocks VQA if user intentionally inspects a password app. | Protects secrets before pixels reach `qwen3-vl:4b` or `glm-ocr`. | **Phase 4** (Vision) |
| **4C** (`OQ-14`, `OQ-21`, `DEC-011`) | Confirm **strict `:cloud` Ollama exclusion**, and keep **Internet Tools** preserved as **Offline-Lock-gated optional** (specify default lock state: `ON` vs `OFF`)? | **Exclude `:cloud` strictly; keep Internet Tools optional behind Offline Lock** | Allow `:cloud` opt-in; remove Internet Tools | **(+)** Guarantees 100% offline core while preserving optional web research.<br>**(–)** Needs explicit default toggle choice (`ON` vs `OFF`). | Resolves offline-core vs Internet Tools tension cleanly. | **Phase 2** (`OQ-14`) / **Phase 5** (`OQ-21`) |

**Owner Response (Group 4):** `[x] Approve All Recommended (4A–4C)` | `Offline Lock Default: [x] ON (Offline-Only) [ ] OFF` (`CONFIRMED` 2026-12-18)

---

## Group 5: Local AI and Voice (`OQ-10`, `OQ-11`, `OQ-12`, `OQ-13`, `OQ-15` | `DEC-007`, `DEC-010`, `DEC-016`, `DEC-017`)

**Group Summary:** Authorize the Apple M5 benchmarking protocol (zero new downloads, **no benchmarks run yet**) and approve baseline voice/memory policies pending empirical results.
- **Recommended Choice:** Run the 5-track M5 benchmark plan; enforce **1–2 concurrent model limit**; test direct `OmniVoice` vs VoiceStudio and prepare **sequential LLM unload or Two-Tier TTS**; target **`Parakeet TDT 0.6B v3 INT8`** primary + `Faster-Whisper` fallback; **Wake-word + Push-to-Talk** default; **SQLite FTS5 first** before choosing a compact embedding model.
- **Alternative Choices:** Allow 3+ resident models; require VoiceStudio GUI only; PTT-only with no wake-word; download a dedicated embedding model immediately.
- **Approval Status:** `PROPOSED` / `UNDECIDED` (Pending Benchmarks)

| ID / Ref | Exact Question | Recommended Default | Alternatives | Concise Pros / Cons | Technical / Product Consequences | Blocks |
|---|---|---|---|---|---|---|
| **5A** (`OQ-10`, `DEC-010`) | Approve the **Apple M5 benchmark plan** (all 5 Ollama + 5 HF voice assets, zero new downloads) and **1–2 concurrent model limit**? | **Approve M5 benchmark plan + 1–2 model cap** | Allow unrestricted residency | **(+)** Prevents 16 GB swap thrashing; data-driven routing.<br>**(–)** Sequential model swaps add latency. | Unlocks final routing assignments without guessing. | **Phase 2** |
| **5B** (`OQ-11`, `OQ-12`, `DEC-016`) | Approve testing **direct `OmniVoice` vs VoiceStudio** (with **Two-Tier TTS / sequential unload** fallback) and **`Parakeet TDT` vs `Faster-Whisper`** STT? | **Direct `OmniVoice` eval + Two-Tier/sequential TTS; `Parakeet` primary STT candidate** | VoiceStudio GUI only; `Whisper Large Turbo` default | **(+)** Solves ~7 GB OmniVoice RAM collision on 16 GB M5.<br>**(–)** Short replies may use lighter TTS if Two-Tier chosen. | Prevents `qwen3.5:9b` + `OmniVoice` OOM crash. | **Phase 2** |
| **5C** (`OQ-13`, `DEC-017`) | Approve **Wake-Word (`openWakeWord`) + Push-to-Talk** default (continuous listening opt-in follow-up window only)? | **Wake-Word + PTT** (opt-in follow-up window) | PTT-only; always-on continuous listening | **(+)** Hands-free UX with low idle CPU/privacy risk.<br>**(–)** Small idle CPU (~2–5%) when wake-word on. | Balances voice-first identity with laptop battery/privacy. | **Phase 2** |
| **5D** (`OQ-15`) | Ship **SQLite FTS5 lexical search first**, deferring download of a compact (< 300 MB) embedding model until post-Phase 2? | **FTS5 first; benchmark 1 compact embedding model later** | Pull embedding model immediately | **(+)** Zero unapproved downloads; immediate offline RAG.<br>**(–)** No semantic similarity until embedding model chosen. | Respects "no unapproved downloads" while keeping RAG functional. | **Phase 3** |

**Owner Response (Group 5):** `[x] Approve All Recommended (5A–5D)` (`CONFIRMED` 2026-12-18 — **benchmarks & embedding selection remain OPEN until tested on M5**)

---

## Final Owner Sign-Off

- `[x]` **Approved Recommended Defaults & `Offline Lock = ON`** (2026-12-18).
- `[ ]` **Pending Gates Before Full Implementation:** Finalize Phase 1 initialization specs, execute Apple M5 read-only benchmarks (`OQ-10`–`OQ-12`), and complete transitive PDF license verification (`OQ-22`) prior to Phase 3.

---

## Related Documentation

- [OWNER_ARCHITECTURE_REVIEW.md](./OWNER_ARCHITECTURE_REVIEW.md) — Full 20-section technical evaluation & readiness assessment.
- [MASTER_PLAN.md](./MASTER_PLAN.md) — Consolidated 36-section master blueprint.
- [MASTER_INDEX.md](./MASTER_INDEX.md) — Complete directory of all **84** documents.
- [DECISION_LOG.md](./19_Decisions_and_Planning/DECISION_LOG.md) — Formal decision registry.
- [OPEN_QUESTIONS.md](./19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Full open-question register (`OQ-01`–`OQ-22`).
