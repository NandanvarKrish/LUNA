# TESTING STRATEGY

> **Decision Status:** `PROPOSED` (Comprehensive Verification Pyramid) | `CONFIRMED` (Honest Reporting & Anti-Hallucination Verification Mandate)

---

## 1. Purpose

Defines how future engineers and AI coding agents must test LUNA across deterministic logic, local AI models, audio/voice pipelines, OS control adapters, security boundaries, and 16 GB unified memory limits—ensuring **no feature is claimed complete without reproducible verification**.

---

## 2. Five-Layer Verification Pyramid (`PROPOSED`)

| Layer | Scope | Execution Frequency | Hardware / Offline Requirement |
|---|---|---|---|
| **1. Unit & Schema Tests** | Tool schemas, path canonicalizer, SQLite migrations, FTS5/RRF math, workflow state machine, policy risk classifier | Every commit / PR (CI + local) | Fast (< 15 s), zero LLM/OS side effects |
| **2. Integration & IPC Tests** | Desktop shell ↔ Core IPC, SQLite WAL + `sqlite-vec`, automation scheduler + crash recovery, plugin subprocess isolation | Every PR | Offline; mocked external OS/network |
| **3. Security & Red-Team Suite** | Symlink escape, `../` traversal, shell injection, indirect prompt injection (HTML/PDF/OCR), TCC denial handling, fail-closed checks | Every security/tool change | Automated adversarial fixtures |
| **4. AI, Vision & Voice Evals** | Tool-call JSON accuracy, **zero false-completion evals**, OCR/VQA accuracy, STT WER, barge-in latency, cold-swap timing | Model/prompt/pipeline changes | Runs against real local models on Apple M5 |
| **5. Resource & Soak Tests** | Peak RAM under 16 GB cap (`9B` + `OmniVoice` contention), 8-hour idle wake-word CPU/battery, emergency `MemoryWarn` eviction | Release candidates | Real Apple M5 16 GB (and constrained VM/profile) |

---

## 3. Mandatory Testing Rules for Future Coding Agents (`CONFIRMED`)

1. **No Fake Passes:** Never report mocked or filtered unit runs as full end-to-end verification. State the exact scope run.
2. **Offline Verification Gate:** Every Tier 0–2 core workflow test suite must pass with outbound internet disabled (`Offline Lock = ON`).
3. **Platform Honesty:** If an OS test ran only on macOS, mark Windows and Linux adapters as `UNVERIFIED` until tested on those OSes.

---

## 4. Related Documentation

- [AI_VOICE_AND_ACTION_VERIFICATION.md](./AI_VOICE_AND_ACTION_VERIFICATION.md) — Concrete eval suites for AI truthfulness, voice, and OS action verification.
- [OBSERVABILITY_LOGGING_AND_RELIABILITY.md](./OBSERVABILITY_LOGGING_AND_RELIABILITY.md) — Structured local logs & crash diagnostics.
- [MODEL_BENCHMARKING_AND_EVALUATION.md](../12_Local_Infrastructure/MODEL_BENCHMARKING_AND_EVALUATION.md) — Hardware & model benchmark protocol.
- [AGENTS.md](../AGENTS.md) — Mandatory agent verification rules.
