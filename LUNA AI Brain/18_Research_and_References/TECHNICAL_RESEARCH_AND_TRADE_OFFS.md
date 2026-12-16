# TECHNICAL RESEARCH AND TRADE-OFFS

> **Decision Status:** `PROPOSED` / Research Analysis (Clearly separated from `CONFIRMED` owner decisions)  
> **Note:** External technical trade-offs documented here inform owner decisions in [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) and **never override** confirmed constraints in [ASSUMPTIONS_AND_CONSTRAINTS.md](../19_Decisions_and_Planning/ASSUMPTIONS_AND_CONSTRAINTS.md).

---

## 1. Local LLM Inference Runtime Trade-Offs (`UNDECIDED`)

| Runtime | How It Works | Strengths on Apple Silicon (M5, 16 GB) | Limitations / Risks | Fit for LUNA |
|---|---|---|---|---|
| **Ollama** | Go/C++ wrapper around `llama.cpp` running as a local HTTP daemon (`localhost:11434`) | Already installed on dev machine with 5 local models (`qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest`); clean `keep_alive` load/unload API; cross-platform | Extra daemon management; slightly less granular Metal KV-cache control than native MLX; `ollama list` mixes local & `:cloud` tags | Strong candidate for fast local v1 integration |
| **Apple MLX (`mlx-lm` / `mlx-vlm`)** | Apple's array framework designed specifically for Apple Silicon unified memory | Typically highest token/s and lowest memory-copy overhead on M-series Macs; native Python integration | **macOS / Apple Silicon only** — cannot run on Windows or Linux | Excellent optional macOS-optimized backend behind an abstraction |
| **`llama.cpp` (direct / bindings)** | C/C++ GGUF inference engine (`llama-server` or bindings) | Maximum cross-platform portability (macOS Metal, Windows Vulkan/CUDA, Linux ROCm/CUDA/CPU); embeddable inside app bundle | Does not directly reuse Ollama's blob store without conversion/resolution; more build/packaging work | Strong long-term cross-platform embedded engine |

**Research Recommendation (`PROPOSED`):** Build a thin **Model Runtime Abstraction Layer** (`RuntimeProvider` interface) supporting Ollama first (zero duplicate downloads on dev machine) while allowing MLX or embedded `llama.cpp` backends later.

---

## 2. Voice Infrastructure Trade-Offs (`UNDECIDED`)

### 2.1 Speech-to-Text (STT) Candidates (Observed in Local HF Cache)
- **Parakeet TDT 0.6B v3 INT8 (`sherpa-onnx`, 660 MB):** Fast non-autoregressive transducer architecture in quantized ONNX; strong candidate for low-latency English/multilingual command transcription on CPU/ANE without touching GPU/Metal needed by LLMs.
- **Faster-Whisper Large V3 Turbo CT2 (1.5 GB):** Very high multilingual accuracy via CTranslate2; heavier memory/compute footprint than Base/Tiny.
- **Faster-Whisper Base (141 MB) & Whisper Tiny ONNX (285 MB):** Ultra-lightweight, ideal for low-RAM fallback or battery-saver mode, with lower accuracy on accents/technical jargon.

### 2.2 Text-to-Speech (TTS) & VoiceStudio Findings
- **Observed Fact (`CONFIRMED` from context & HF cache):** `k2-fsa/OmniVoice` (3.1 GB cache, 2.3 GB `model.safetensors` + `audio_tokenizer`) was tested via **VoiceStudio**, consuming **~7 GB RAM during generation** and releasing memory when idle.
- **Key Unverified Risk:** It is **unknown** whether VoiceStudio exposes a stable programmatic local API (HTTP/WebSocket/CLI) or only a GUI.
- **Memory Trade-Off:** On a 16 GB machine, holding a 7.6 GB LLM (`qwen3.5:9b`) *and* triggering a ~7 GB TTS spike simultaneously risks macOS memory compression or swap thrashing. Possible mitigations (`PROPOSED`):
  1. Unload/park LLM or use a smaller 4–5 GB LLM during heavy TTS generation.
  2. Benchmark direct `OmniVoice` inference (e.g., quantized/MPS vs VoiceStudio wrapper) to measure true minimum RAM.
  3. Evaluate a lightweight fallback TTS (e.g., Kokoro/Piper/native macOS AVSpeechSynthesizer) for rapid system confirmations (<150 ms latency, <300 MB RAM).

---

## 3. Computer Control & Accessibility Trade-Offs

- **Semantic Accessibility Trees (macOS `AXUIElement`, Windows UIA, Linux AT-SPI)** provide structured UI element roles, labels, and bounds without fragile pixel coordinates, **but** fail on custom-rendered canvas apps, games, and unlabelled Electron widgets.
- **Vision + Coordinate Grounding (`mss` + `qwen3-vl:4b` / `glm-ocr:latest` + `PyAutoGUI`/CGEvent)** works across visual surfaces where accessibility fails, **but** is slower, more sensitive to display scaling/Retina DPI, and harder to verify cleanly.
- **Hybrid Escalation (`PROPOSED`):** Prefer native OS APIs / AppleScript / CLI first → Accessibility tree second → Visual grounding + OCR as explicit fallback, always followed by post-action state verification.

---

## 4. Storage & Retrieval Trade-Offs

- **SQLite + FTS5 + `sqlite-vec` (`PROPOSED`):** Single-file, ACID-compliant, zero-daemon, native full-text BM25 + vector similarity in one database, easily encrypted or backed up.
- **Alternatives:** DuckDB (analytical strengths, less suited for frequent small OLTP writes), Qdrant/Chroma (extra process/heavy Python dependency), JSON (`LEGACY` — rejected for concurrent/searchable memory).

---

## 5. Related Documentation

- [TECHNOLOGY_STACK_EVALUATION.md](../11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md) — Full evaluation matrices for every candidate.
- [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) — Complete local model inventory.
- [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) — Deep dive on cached voice assets.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — 16 GB unified memory analysis.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Decisions informed by this research.
- [GLOSSARY.md](./GLOSSARY.md) — Definitions of technical terms referenced above.
