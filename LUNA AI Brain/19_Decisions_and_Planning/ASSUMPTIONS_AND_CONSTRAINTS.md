# ASSUMPTIONS AND CONSTRAINTS

> **Status:** `CONFIRMED` (Hard Constraints) & `PROPOSED` (Engineering Assumptions)

---

## 1. Confirmed Hard Constraints (`CONFIRMED`)

These constraints come directly from project directives and verified environment inspection:

| Category | Constraint | Architectural Impact |
|---|---|---|
| **Form Factor** | Must run as a **desktop application** (not a web-only SaaS or mobile app). | Requires native desktop shell, tray/menu-bar presence, global hotkeys, and local IPC. |
| **Local-First Core** | Core intelligence, reasoning, routing, voice, vision/OCR, memory, and automation **must run locally**; cloud AI must **never** be mandatory. | No dependency on Gemini, OpenAI, Anthropic, or Ollama `:cloud` tags for core flows. |
| **Offline Capability** | Core assistant functionality must work **without internet connectivity**. | Local model weights, SQLite DB, embeddings, and local UI assets must operate 100% offline. |
| **Optional Internet** | Internet access is allowed strictly as an optional capability (web search, browsing, downloads). | Network layer must fail gracefully offline and be gated by user/permission controls. |
| **Voice-First + Multimodal** | Voice is a primary input/output channel; text and visual GUI must also remain fully supported. | Voice cannot be bolted on late, nor can users be forced into voice-only interaction. |
| **Truthfulness & Verification** | LUNA must **never falsely claim** an action completed; outcomes must be verified and failures/uncertainties reported honestly. | Every tool must return structured post-condition checks; LLM output must reflect actual tool results. |
| **Asset Reuse & No Duplicate Downloads** | Evaluate and benchmark existing local Ollama and HF voice models before downloading additional weights. | Model registry must inspect existing local caches first. |
| **Unified Memory Budget (Dev Baseline)** | Current development machine has **16 GB unified memory** (`Apple M5`, macOS 27.0.1, `512 GB` SSD / `236 Gi` free). | Strict limit on concurrent models (prefer 1–2 resident models max); aggressive idle eviction; careful handling of OmniVoice's ~7 GB peak RAM. |
| **Planning Before Coding** | Planning and architecture documentation must be completed and reviewed before building LUNA. | No premature implementation, dependency installation, or model downloads during planning. |

---

## 2. Explicit Technical & Product Assumptions (`PROPOSED` — Require Validation)

1. **Dev Machine != Minimum End-User Spec:** While LUNA is benchmarked on Apple M5 / 16 GB RAM, target minimum hardware for end users (e.g., 8 GB vs 16 GB RAM, Intel/AMD vs Apple Silicon) is still `UNDECIDED` (`OQ-16`).
2. **Existing Cache Integrity:** Local Ollama models and Hugging Face voice caches (`OmniVoice`, `Parakeet TDT`, `Faster-Whisper`, `Whisper Tiny`) exist on disk (`VERIFIED`), **but** runtime usability, VoiceStudio API availability, and clean checksums (given `.incomplete` temp blobs in HF `blobs/`) are **unverified** and assumed to need validation before integration.
3. **OS Automation Limits:** Native OS Accessibility APIs (macOS `AXUIElement`, Windows UIA, Linux AT-SPI) do not expose every third-party app's internals uniformly (e.g., custom OpenGL/Metal games, some Electron/Canvas apps, protected OS prompts). LUNA must assume **partial UI controllability** and never promise universal GUI control.
4. **Sequential Model Switching Latency:** Limiting resident models to 1–2 means switching between heavy models (e.g., `qwen3.5:9b` at 7.6 GB and `OmniVoice` at ~7 GB peak) incurs load/unload latency or swap pressure unless orchestrated carefully.
5. **Single-User Local Trust Boundary:** Desktop LUNA initially assumes a single local OS user profile per workspace, while still defending against malicious web content, prompt injection in documents/screens, and untrusted plugins.

---

## 3. Dependency & Risk Implications

- **Memory Contention Risk:** Loading `qwen3.5:9b` (7.6 GB) + `OmniVoice` (~7 GB peak) + `Faster-Whisper Large V3 Turbo` (1.5 GB) simultaneously exceeds 16 GB once macOS (~3–4 GB) and the desktop UI are included. See [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md).
- **Platform Divergence Risk:** macOS TCC permissions (Microphone, Accessibility, Screen Recording, Automation/AppleEvents) require explicit user grants and notarized app signing for smooth UX.

---

## 4. Related Documentation

- [PROJECT_CONTEXT.md](../PROJECT_CONTEXT.md) — Verified local hardware and model inventory.
- [DECISION_LOG.md](./DECISION_LOG.md) — Formal record of confirmed constraints.
- [OPEN_QUESTIONS.md](./OPEN_QUESTIONS.md) — Unresolved scope/hardware questions.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — Concrete RAM/CPU/thermal budgets.
- [HARDWARE_CONSTRAINTS_AND_SCALING.md](../12_Local_Infrastructure/HARDWARE_CONSTRAINTS_AND_SCALING.md) — Scaling down to 8 GB or up to 32+ GB systems.
