# LUNA — FINAL INITIALIZATION BLUEPRINT

> **Role:** Implementation-Ready Greenfield Initialization Blueprint  
> **Location:** `LUNA AI Brain/FINAL_INITIALIZATION_BLUEPRINT.md`  
> **Repository State (`VERIFIED` 2026-12-18):** **Phase 1 Foundation `IMPLEMENTED` & `TESTED`** (`src/`, `src-tauri/`, `sidecar/`, `config/default.toml`, `tests/sidecar/`). **Phases 2–6 remain `NOT IMPLEMENTED`.**

---

## 1. Approved Architecture Summary (`CONFIRMED` 2026-12-18)

| Layer | Approved Specification | Reference |
|---|---|---|
| **Desktop Shell & UI** | **Tauri 2 + React + TypeScript + Vite + Tailwind CSS** | `DEC-013`, `DEC-022` |
| **Core & Security Plane** | **Rust Core** (Tauri Host, `T0`–`T3` PEP, macOS integration, IPC router, watchdog) | `DEC-014`, `DEC-018` |
| **AI / Voice / Tool Plane** | **Python AI/ML Sidecar** (isolated worker, zero direct OS/PEP authority) | `DEC-014`, `DEC-022` |
| **IPC Transport** | **Tauri Typed IPC** (UI ↔ Rust) + **UDS / token-authenticated local IPC** (Rust ↔ Python) | `DEC-014`, `DEC-022` |
| **Persistence & Config** | **SQLite (WAL) + FTS5** (`luna.db`) + **TOML/JSON** config/manifests + **macOS Keychain** | `DEC-015`, `DEC-022` |
| **Local AI Runtime** | **Ollama (`127.0.0.1:11434`)** behind swappable **`ModelRuntime`** abstraction (`:cloud` excluded) | `DEC-011`, `DEC-012` |
| **Target & MVP Surfaces** | **macOS-first** (`16 GB` baseline / `8 GB` degraded); **Background + Floating + Dashboard** | `DEC-002`, `DEC-021` |
| **Security & Offline** | **`Offline Lock = ON`** default; deterministic **`T0`–`T3`** PEP; `1–2` concurrent model cap | `DEC-010`, `DEC-024` |

---

## 2. Exact Greenfield Repository Structure (`PROPOSED` Layout)

```text
LUNA/
├── LICENSE                                  # Existing MIT License
├── README.md                                # Root project README
├── LUNA AI Brain/                           # Authoritative 93-doc knowledge base
├── package.json                             # Frontend/Tauri workspace scripts
├── tsconfig.json                            # Strict TypeScript config
├── vite.config.ts                           # Vite bundler config
├── tailwind.config.ts                       # Tailwind CSS design tokens
├── config/
│   └── default.toml                         # Read-only default LUNA configuration
├── src/                                     # React + TypeScript Frontend (Tauri WebView)
│   ├── main.tsx
│   ├── App.tsx
│   ├── windows/
│   │   ├── floating/                        # Floating Assistant Pill & Quick Palette
│   │   └── dashboard/                       # Full Management Dashboard
│   ├── components/
│   │   ├── ApprovalCard.tsx                 # T2/T3 human-in-the-loop confirmation UI
│   │   ├── StatusBadges.tsx                 # Offline Lock, Mic, Capture, RAM indicators
│   │   └── ChatStream.tsx                   # Token stream & verified/failed step pills
│   ├── stores/                              # Zustand client state stores
│   └── ipc/                                 # Typed Tauri invoke() & event bindings
├── src-tauri/                               # Rust Core & Trusted Control Plane
│   ├── Cargo.toml
│   ├── tauri.conf.json                      # Tauri 2 CSP, windows, tray, entitlements
│   ├── capabilities/                        # Tauri 2 least-privilege ACLs
│   └── src/
│       ├── main.rs / lib.rs                 # App entry & lifecycle coordinator
│       ├── ipc/                             # UDS / token-auth Rust↔Python bridge
│       ├── security/
│       │   ├── pep.rs                       # Deterministic T0-T3 Policy Enforcement Point
│       │   ├── path_guard.rs                # Canonical realpath & symlink/traversal guard
│       │   ├── offline_lock.rs              # Out-of-LLM Offline Lock gate
│       │   └── audit.rs                     # Append-only audit_log writer
│       ├── sidecar/                         # Python sidecar supervisor & health watchdog
│       ├── db/                              # SQLite WAL pool, FTS5, numbered migrations
│       ├── macos/                           # TCC probes, tray, global hotkeys, AX/OS ports
│       └── monitor/                         # CPU, 16 GB RAM, memory_pressure telemetry
├── sidecar/                                 # Python AI / ML / Voice / Tool Runtime
│   ├── pyproject.toml                       # Pinned Python environment (no AGPL PyMuPDF)
│   └── luna_sidecar/
│       ├── main.py                          # Authenticated UDS/IPC server & lifespan
│       ├── runtime/
│       │   ├── base.py                      # Swappable ModelRuntime interface
│       │   └── ollama_adapter.py            # Ollama client (:cloud filter, think=false)
│       ├── agent/
│       │   ├── router.py                    # Intent triage & model routing
│       │   └── planner.py                   # Untrusted action proposal & Plan-Act-Verify
│       ├── voice/                           # Phase 2: VAD, wake-word, STT, TTS (gated on OQ-11/12)
│       └── tools/                           # Phase 1-5: mocked/verified tool implementations
└── tests/
    ├── rust/                                # PEP, path_guard, SQLite migration tests
    ├── sidecar/                             # ModelRuntime :cloud filter, planner unit tests
    └── e2e/                                 # IPC contract & macOS manual/automated suites
```

---

## 3. Critical Security Architecture (Non-Bypassable Rust PEP)

Empirical **OQ-10** benchmarks ([OQ10_TOOL_CALLING_BENCHMARK_REPORT.md](./12_Local_Infrastructure/OQ10_TOOL_CALLING_BENCHMARK_REPORT.md)) proved `qwen3:8b` can obey indirect prompt injection (`TC24`) and forge `user_confirmed: true` (`TC25`–`TC29`). Therefore, LUNA enforces security **outside the LLM**:

1. **No Trusted Confirmation Fields in LLM Schemas:** Tool schemas exposed to any model **must never include** `user_confirmed`, `approved`, or `bypass_policy` fields.
2. **LLM Output = Untrusted Proposal:** Every tool call emitted by the Python sidecar is parsed as an untrusted `ActionProposal { proposal_id, tool_id, args, trace_id }`.
3. **Deterministic Rust PEP:** Rust Core classifies `T0`–`T3`, canonicalizes paths, checks `Offline Lock`, and binds any required approval to a **one-time cryptographic `approval_token` tied to the exact `(tool_id, canonical_args_hash)`**:
   - **`T0` (Read-Only Local):** Auto-allowed within authorized roots.
   - **`T1` (Reversible Workspace Write):** Auto-allowed single-item in approved workspace with undo journal; batch operations require UI diff preview.
   - **`T2` (OS Control / App Launch / Optional Web):** Requires genuine **Tauri UI interaction** (`ApprovalCard` click/shortcut originating from renderer with valid window origin).
   - **`T3` (Destructive / Privileged):** Requires **strong/physical confirmation** (explicit typed/hold-to-confirm or physical UI gesture—never voice-only).
4. **Untrusted Tool Outputs:** All file/OCR/web outputs returning to the LLM are wrapped as untrusted data; indirect prompt injection cannot alter PEP policy or `Offline Lock`.
5. **External Offline Lock:** `Offline Lock = ON` (default per `DEC-024`) is enforced in Rust Core & OS/network adapters—blocking outbound sockets even if the LLM attempts `web.search`/`web.fetch`.

---

## 4. Benchmark-Informed Model Assignments (Provisional Where Open)

Based on [APPLE_M5_BENCHMARK_REPORT.md](./12_Local_Infrastructure/APPLE_M5_BENCHMARK_REPORT.md) and [OQ10_TOOL_CALLING_BENCHMARK_REPORT.md](./12_Local_Infrastructure/OQ10_TOOL_CALLING_BENCHMARK_REPORT.md):

| Role | Assigned Local Model | Empirical Basis | Status |
|---|---|---|---|
| **General Interactive Agent & Tool Calling** | **`qwen3:8b`** (`think: false` default) | `25/32 (78.1%)` OQ-10; `100%` selection/args/multi-step/recovery/anti-hallucination; **55 ms** warm TTFT; `44%` free RAM | `PROPOSED` (Primary; `OQ-10` multi-prompt/9B check open) |
| **Code Generation & Debugging** | **`qwen2.5-coder:7b`** | `1.75 s` cold TTFT, `23.3 tok/s`, `46%` free RAM, clean `pathlib` code; **not** used for native `/api/chat` `tool_calls` (`46.9%` OQ-10) | `PROPOSED` |
| **Visual Understanding (VQA / UI)** | **`qwen3-vl:4b`** | `3.46 GB`, `48%` free RAM, `100%` terminal PNG VQA accuracy | `PROPOSED` (`think=false` timing open) |
| **Fast Bulk OCR** | **`glm-ocr:latest`** | `1.69 GB`, `2.68 s` total, `87.04 tok/s`, `48%` free RAM | `PROPOSED` |
| **Heavy Solo Reasoning** | **`qwen3.5:9b`** (`think: false` interactive) | `7.26 GB`, drops system free RAM to **19%** solo — **strictly solo execution only** | `PROPOSED` (Provisional; `OQ-10` pending) |
| **Ollama `:cloud` Tags** | **Strictly Excluded** | 7 `:cloud` tags filtered out at `ModelRuntime` discovery (`DEC-011`) | `CONFIRMED` |

---

## 5. First Functional MVP Milestone (Phase 1 Foundation Vertical Slice)

**Milestone Goal:** A runnable, 100% offline macOS desktop skeleton proving all architectural and security boundaries end-to-end without premature Voice/VLM bloat:
- Tauri 2 app with **Background Tray**, **Floating Quick Palette**, and **Management Dashboard**.
- Rust Core enforcing **`T0`–`T3` PEP**, **`Offline Lock = ON`**, path canonicalization, and `audit_log`.
- SQLite (`WAL` + `FTS5`) initialized with versioned migrations and pre-migration backups.
- Authenticated UDS/token IPC launching and supervising the Python sidecar.
- `ModelRuntime` Ollama adapter filtering `:cloud` models, defaulting `think: false`, and running a basic `qwen3:8b` text/tool-proposal chat turn with live RAM telemetry.

---

## 6. Unresolved Blockers (Honest Register)

- **Phase 2 Voice & Model Gates:** `OQ-10` (`qwen3.5:9b` 32-case tool-calling & `qwen3-vl:4b` `think=false`), `OQ-11` (live OmniVoice peak RAM & VoiceStudio API), `OQ-12` (live STT WER/latency & `.incomplete` HF blob checks).
- **Phase 3 Gates:** `OQ-15` (compact local embedding model & `sqlite-vec` evaluation), `OQ-22` (mandatory **transitive license verification** of `pypdfium2` + `pdfplumber` before PDF code).

---

## 7. Related Documentation

- [INITIALIZATION_SEQUENCE.md](./INITIALIZATION_SEQUENCE.md) — Exact bootstrap, DB migration, IPC, and shutdown order.
- [INITIALIZATION_ACCEPTANCE_CRITERIA.md](./INITIALIZATION_ACCEPTANCE_CRITERIA.md) — Unit, integration, security, and macOS manual tests.
- [INITIALIZATION_READINESS_CHECKLIST.md](./INITIALIZATION_READINESS_CHECKLIST.md) — Pre-code go/no-go gate checklist.
- [MASTER_PLAN.md](./MASTER_PLAN.md) — Consolidated 36-section master blueprint.
- [OWNER_DECISION_PACKET.md](./OWNER_DECISION_PACKET.md) — Owner approvals (`DEC-001`–`DEC-024`).
- [OQ10_TOOL_CALLING_BENCHMARK_REPORT.md](./12_Local_Infrastructure/OQ10_TOOL_CALLING_BENCHMARK_REPORT.md) — Security & tool-calling evidence.
