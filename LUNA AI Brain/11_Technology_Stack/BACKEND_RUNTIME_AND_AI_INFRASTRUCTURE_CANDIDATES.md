# BACKEND RUNTIME AND AI INFRASTRUCTURE CANDIDATES

> **Decision Status:** `UNDECIDED` (`OQ-06`, `OQ-07` — Requires Owner Approval)  
> **Supports Subsystems:** `2. LUNA Core`, `3. AI Intelligence`, `4. Model Runtime Layer`, `5. Voice Engine`

---

## 1. Backend & System Layer Candidates (`UNDECIDED`)

### Hybrid Architecture: Rust (Tauri Host) + Python / FastAPI Sidecar (`PROPOSED` Candidate)
- **What It Does:** Rust owns the Tauri desktop shell, tray, global hotkeys, low-overhead system monitoring, and security gateway; a managed local **Python + FastAPI** sidecar (loopback HTTP/WebSocket or UDS) handles AI orchestration, voice pipelines (`sounddevice`, `sherpa-onnx`, `faster-whisper`, `OmniVoice`, `Silero VAD`, `openWakeWord`, `DeepFilterNet`), document parsing (`PyMuPDF`, `python-docx`), and Playwright.
- **Advantages:** Leverages Python's unmatched local AI/audio/document ecosystem without forcing Rust FFI bindings for every ML library, while keeping desktop shell & permissions fast and native in Rust.
- **Disadvantages:** Packaging a bundled Python runtime increases installer size (~150–300 MB) and requires careful sidecar lifecycle/health supervision so orphaned Python processes never linger after app quit.
- **Alternatives:**
  - **Pure Rust Backend:** Minimal RAM/binary size, zero Python packaging, **but** poor/immature ecosystem for `OmniVoice`, `DeepFilterNet`, `openWakeWord`, and `python-docx`.
  - **Pure Python Backend + Thin Shell:** Simple single backend, **but** weaker native OS UI/hotkey integration than Rust/Tauri.
- **Recommendation:** `PROPOSED` **Rust Host + Python/FastAPI Sidecar** (with clean IPC contract so heavy modules can migrate to Rust later if needed). **Status: `UNDECIDED`.**

---

## 2. Local AI Runtime Candidates (`UNDECIDED` — `OQ-07`)

| Criterion | Ollama | `llama.cpp` (`llama-server` / bindings) | Apple `MLX` (`mlx-lm` / `mlx-vlm`) |
|---|---|---|---|
| **What It Does** | Local model manager & HTTP server (`localhost:11434`) | Direct C/C++ GGUF inference engine | Apple Silicon unified-memory ML framework |
| **Reuse of Existing Local Models** | **Immediate (`VERIFIED`):** All 5 owner models (`qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest`) are already in Ollama | Needs GGUF path extraction or separate GGUF files | Needs MLX-format weights (would duplicate disk downloads unless converted) |
| **Advantages** | Zero duplicate download on dev machine; simple `keep_alive` load/unload; cross-platform | Embeddable directly inside LUNA bundle; no external daemon; fine-grained GPU/KV flags; cross-platform | Fastest unified-memory throughput & lowest copy overhead on M-series Macs |
| **Disadvantages** | External daemon dependency; `ollama list` includes `:cloud` tags that must be filtered | More C++ build/packaging effort across macOS Metal / Win CUDA / Linux | **macOS Apple Silicon only** (zero Windows/Linux support) |
| **Security & Reliability** | Localhost HTTP (ensure bound strictly to `127.0.0.1`) | In-process or private UDS; strongest containment | In-process Python/Swift; private to app |
| **Recommendation** | **Start with Ollama adapter** behind a **Model Runtime Abstraction Layer** so `llama.cpp` or `MLX` can be plugged in after benchmarks | Best long-term embedded cross-platform engine | Best optional Apple Silicon acceleration tier |

---

## 3. Related Documentation

- [TECHNOLOGY_STACK_EVALUATION.md](./TECHNOLOGY_STACK_EVALUATION.md) — Master technology matrix.
- [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) — Verified Ollama & HF assets.
- [MODEL_ROUTING_AND_ORCHESTRATION.md](../03_AI_Intelligence/MODEL_ROUTING_AND_ORCHESTRATION.md) — Runtime abstraction contract.
- [TECHNICAL_RESEARCH_AND_TRADE_OFFS.md](../18_Research_and_References/TECHNICAL_RESEARCH_AND_TRADE_OFFS.md) — Deep comparison notes.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-06` and `OQ-07`.
