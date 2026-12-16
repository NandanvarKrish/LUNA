# LOCAL AI MODELS

> **Decision Status:** `VERIFIED` (Installed on Dev Machine) | `PROPOSED` (Candidate Role Mapping) | `UNDECIDED` (Final Model Assignments & Runtime, `OQ-07`, `OQ-10`, `OQ-14`, `OQ-15`)

---

## 1. Local-First Model Policy (`CONFIRMED`)

- Core intelligence, coding, vision, OCR, and voice processing **must run locally** without mandatory cloud APIs.
- Existing local models **must be evaluated and benchmarked** before downloading new or duplicate weights.
- **Exclusion Rule (`PROPOSED` / Enforces `DEC-003`):** Any remote `:cloud` model tags in Ollama must be excluded from LUNA's local model router (`DEC-011`).

---

## 2. Verified Ollama Model Inventory (`ollama list` — 2026-12-17)

### 2.1 Local Models Installed (~23.5 GB Total)

| Model Name | Ollama ID | Disk Size | Candidate LUNA Role (`PROPOSED`) | Features Supported | Status |
|---|---|---:|---|---|---|
| **`qwen3.5:9b`** | `d63f830f28d5` | **7.6 GB** | Primary general intelligence, complex reasoning, multi-step planning | AI Assistant, Automation compiler, Memory synthesis, Internet summarization | Candidate (`UNDECIDED`) |
| **`qwen3:8b`** | `500a1f067a9f` | **5.2 GB** | Lighter general-purpose intelligence & faster conversational fallback | AI Assistant, Productivity, Media/Control intent | Candidate (`UNDECIDED`) |
| **`qwen2.5-coder:7b`** | `dae161e27b0e` | **4.7 GB** | Coding, technical debugging, terminal/package troubleshooting | AI Assistant (code mode), Automation, Package Mgmt | Candidate (`UNDECIDED`) |
| **`qwen3-vl:4b`** | `a1b29c246319` | **3.3 GB** | Multimodal screen understanding, VQA, Tier 3 UI grounding | Screen Tools & Vision, Computer Control fallback | Candidate (`UNDECIDED`) |
| **`glm-ocr:latest`** | `89d735dd9c07` | **2.7 GB** | Specialized OCR, terminal error text, scanned PDF extraction | Screen Tools & Vision, File Utilities (PDF OCR) | Candidate (`UNDECIDED`) |

### 2.2 Remote `:cloud` Tags Observed (Excluded from Core)

Direct inspection also detected 7 cloud-tagged entries in `ollama list` (`qwen3.5:397b-cloud`, `kimi-k2.7-code:cloud`, `deepseek-v4-flash:cloud`, `deepseek-v4-flash:0731-cloud`, `gpt-oss:120b-cloud`, `nemotron-3-ultra:cloud`, `kimi-k3:cloud`). Because these depend on remote cloud servers, LUNA's model discovery must **filter out `:cloud` models** from local core routing (`OQ-14`).

---

## 3. Verified Local Voice Cache Inventory (~5.7 GB Total)

See full inspection details in [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md):
- **TTS:** `k2-fsa/OmniVoice` (3.1 GB on disk; ~7 GB peak RAM reported via VoiceStudio).
- **STT:** `Parakeet TDT 0.6B v3 INT8` (660 MB), `Faster-Whisper Large V3 Turbo` (1.5 GB), `Whisper Tiny ONNX` (285 MB), `Faster-Whisper Base` (141 MB).

---

## 4. Identified Inventory Gap: Local Embedding Model (`OQ-15`)

Neither `ollama list` nor `~/.cache/huggingface/hub` currently contains a dedicated lightweight text-embedding model for `sqlite-vec` semantic memory retrieval. Before downloading one:
- Benchmark whether `qwen3:8b` / FTS5 suffices initially, OR select one compact (< 300 MB) embedding model (`nomic-embed-text`, `bge-small-en-v1.5`, or `all-MiniLM-L6-v2`) after owner approval.

---

## 5. Model Lifecycle Rules (`PROPOSED`)

1. **Startup Discovery:** Query Ollama/HF caches read-only; verify snapshot integrity before marking any model `READY`.
2. **No Silent Background Downloads:** Never auto-pull multi-GB weights without explicit owner confirmation and disk-space check.
3. **1–2 Concurrent Model Limit:** Coordinate loads/unloads via [RESOURCE_MANAGEMENT.md](./RESOURCE_MANAGEMENT.md).

---

## 6. Related Documentation

- [MODEL_BENCHMARKING_AND_EVALUATION.md](./MODEL_BENCHMARKING_AND_EVALUATION.md) — Benchmark suite to finalize assignments.
- [MODEL_ROUTING_AND_ORCHESTRATION.md](../03_AI_Intelligence/MODEL_ROUTING_AND_ORCHESTRATION.md) — How requests route across these models.
- [RESOURCE_MANAGEMENT.md](./RESOURCE_MANAGEMENT.md) — Memory budget for these exact GB sizes.
- [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) — Deep dive on cached voice assets.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-10`, `OQ-11`, `OQ-12`, `OQ-14`, `OQ-15`.
