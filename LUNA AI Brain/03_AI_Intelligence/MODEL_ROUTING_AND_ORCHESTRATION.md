# MODEL ROUTING AND ORCHESTRATION

> **Decision Status:** `PROPOSED` (Routing Strategy) | `UNDECIDED` (Final Model Assignments Pending Benchmarks, `OQ-10`)

---

## 1. Purpose

On a 16 GB Apple M5 machine, LUNA cannot keep five local models loaded simultaneously (`qwen3.5:9b` 7.6 GB + `qwen3:8b` 5.2 GB + `qwen2.5-coder:7b` 4.7 GB + `qwen3-vl:4b` 3.3 GB + `glm-ocr:latest` 2.7 GB = **23.5 GB** on disk/weights alone, before KV cache, macOS, and VoiceStudio/STT!). **Model Routing and Orchestration** ensures every request uses the *smallest capable local model* while obeying the **1–2 concurrent resident model cap**.

---

## 2. Candidate Local Routing Table (`PROPOSED` — Subject to Benchmark)

| Task Category | Primary Candidate | Size | Fallback / Lightweight Option | Notes |
|---|---|---:|---|---|
| **Deterministic Fast-Path** (media play/pause, timer, mic mute) | *None (Rule/Regex + Classifier)* | 0 GB | `qwen3:8b` | Zero LLM load latency (< 50 ms) |
| **Complex Reasoning, Multi-Step Planning, Tool Calling** | `qwen3.5:9b` | 7.6 GB | `qwen3:8b` (5.2 GB) | Heavyweight; requires unloading other large models first |
| **General Chat, Quick Q&A, Summaries** | `qwen3:8b` or `qwen3.5:9b` | 5.2 / 7.6 GB | — | Benchmark speed vs tool-call accuracy (`OQ-10`) |
| **Coding, Scripting, Workflow DSL, Terminal Debug** | `qwen2.5-coder:7b` | 4.7 GB | `qwen3.5:9b` | Specialized code generation & debugging |
| **Screen Understanding, VQA, UI Grounding** | `qwen3-vl:4b` | 3.3 GB | — | Multimodal vision-language |
| **Pure OCR / Scanned PDF Text Extraction** | `glm-ocr:latest` | 2.7 GB | `qwen3-vl:4b` | Lighter specialized OCR footprint |
| **Ollama `:cloud` Tags** | *EXCLUDED* | — | — | Violates `CONFIRMED` local-first core (`DEC-011`) |

---

## 3. Routing & Memory Orchestration Rules (`PROPOSED`)

1. **Residency Awareness First:** Before loading a new model, the Router checks what is already warm in the **Model Runtime Layer** and live RAM headroom from **System Monitoring Engine**.
   - Example: If `qwen3.5:9b` (7.6 GB) is already warm and the user asks a quick coding question, keep `qwen3.5:9b` if it satisfies quality rather than paying a 5–10 s swap penalty to `qwen2.5-coder:7b`—unless deep code synthesis is needed.
2. **Hard Concurrency Cap (1–2 Models Max):**
   - Heavyweight tier (`qwen3.5:9b`, 7.6 GB) runs **solo** as the active LLM when voice TTS (`OmniVoice`, ~7 GB peak) may run sequentially after it.
   - Vision (`qwen3-vl:4b`, 3.3 GB) + compact LLM (`qwen2.5-coder:7b`, 4.7 GB) can theoretically coexist briefly (~8 GB weights) only if `OmniVoice` and heavy background apps are idle; otherwise sequential swap is safer.
3. **Sequential Voice + LLM Coordination:**
   - Capture audio via lightweight STT (`Parakeet TDT` 660 MB or `Faster-Whisper Base` 141 MB).
   - Run LLM reasoning → stream text tokens.
   - If TTS requires `OmniVoice` (~7 GB peak), either unload/park the 9B LLM before heavy synthesis or use a lightweight TTS path (`OQ-11`).
4. **Idle TTL Eviction:** Unload unused LLMs/VLMs after configurable idle timeout (e.g., 3–5 minutes) or immediately on `Game Mode` / `MemoryWarn` signal.

---

## 4. Model Runtime Abstraction (`PROPOSED`)

All routing talks to a uniform `ModelRuntime` contract:
- `list_local_models()` (filtering out `:cloud` tags by default)
- `get_resident_models()`
- `load_model(id, ttl)` / `unload_model(id)`
- `generate_stream(model_id, messages, tools, options)`
- `generate_vision(model_id, images, prompt)`

This allows switching between **Ollama**, **llama.cpp**, and **MLX** (`OQ-07`) without rewriting AI orchestration logic.

---

## 5. Related Documentation

- [AI_ARCHITECTURE.md](./AI_ARCHITECTURE.md) — Upstream cognitive architecture.
- [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) — Complete verified inventory.
- [MODEL_BENCHMARKING_AND_EVALUATION.md](../12_Local_Infrastructure/MODEL_BENCHMARKING_AND_EVALUATION.md) — How candidate assignments will be validated.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — Unified memory budget math.
- [BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md](../11_Technology_Stack/BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md) — Ollama vs llama.cpp vs MLX.
