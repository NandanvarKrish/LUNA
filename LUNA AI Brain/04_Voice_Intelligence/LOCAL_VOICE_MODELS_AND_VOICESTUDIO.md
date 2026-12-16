# LOCAL VOICE MODELS AND VOICESTUDIO EVALUATION

> **Decision Status:** `VERIFIED` (Disk Presence in `~/.cache/huggingface/hub`) | `UNVERIFIED` (Checksum Completeness & Runtime Integration) | `UNDECIDED` (Final STT & TTS Selections, `OQ-11`, `OQ-12`)

---

## 1. Verified Local Hugging Face Cache Inventory

Direct inspection of `~/.cache/huggingface/hub` on 2026-12-17 confirmed **5 voice model caches** (~5.7 GB total on disk), populated alongside `voicestudio-revision` markers:

| HF Repo / Cache Folder | Disk Size | Observed Snapshot Files (`VERIFIED`) | Integrity Caveats Observed | Candidate Role (`PROPOSED`) |
|---|---:|---|---|---|
| `models--k2-fsa--OmniVoice` | 3.1 GB | `model.safetensors` (2.3 GB), `audio_tokenizer/` (~805 MB), `tokenizer.json` (11 MB), `config.json`, `chat_template.jinja` | Stale `.incomplete` file (10 MB) remains in `blobs/` alongside completed files | High-quality local TTS |
| `models--deepdml--faster-whisper-large-v3-turbo-ct2` | 1.5 GB | `model.bin` (1.62 GB), `config.json`, `tokenizer.json`, `vocabulary.json`, `preprocessor_config.json` | Stale `.incomplete` file (41 MB) in `blobs/` | High-accuracy multilingual STT |
| `models--csukuangfj--sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8` | 660 MB | `encoder.int8.onnx` (652 MB), `decoder.int8.onnx` (11.8 MB), `joiner.int8.onnx` (6.4 MB), `tokens.txt`, `test_wavs/` | Stale `.incomplete` file (20 MB) in `blobs/` | Fast, low-RAM ONNX STT (`PROPOSED` primary) |
| `models--csukuangfj--sherpa-onnx-whisper-tiny` | 285 MB | `tiny-encoder.onnx`, `tiny-encoder.int8.onnx`, `tiny-decoder.onnx`, `tiny-decoder.int8.onnx`, `tiny-tokens.txt` | Stale `.incomplete` files in `blobs/` | Ultra-lightweight / low-power STT |
| `models--Systran--faster-whisper-base` | 141 MB | `model.bin` (145 MB), `config.json`, `tokenizer.json`, `vocabulary.txt` | Clean snapshot observed | Balanced lightweight STT fallback |

> **Critical Validation Rule:** Before LUNA depends on any cached directory, a startup/benchmark script must load the model in its target runtime (`sherpa-onnx`, `faster-whisper`, or `OmniVoice` loader) and verify checksums/inference rather than assuming the cache entry is healthy.

---

## 2. VoiceStudio & OmniVoice Integration Analysis

### 2.1 Known Owner Observations (`CONFIRMED` from Context)
- **VoiceStudio** has been tested locally on the owner's Mac as a free, open-source ElevenLabs alternative.
- It uses **~7 GB RAM during generation**, and **releases that memory while idle** (does not hold 7 GB continuously).
- Notice the `voicestudio-revision` marker files inside the HF cache folders—indicating VoiceStudio downloaded/managed these local assets.

### 2.2 Critical Unknowns (`UNVERIFIED`)
1. **API Availability:** Does VoiceStudio expose a local HTTP/WebSocket/CLI API suitable for headless LUNA integration, or is it a standalone desktop GUI? **Do not assume an API exists without verifying.**
2. **Direct `OmniVoice` Reuse:** Can LUNA invoke `k2-fsa/OmniVoice` directly via Python/PyTorch/MLX/ONNX using the already-cached `c5fdb5cc...` snapshot—avoiding a separate VoiceStudio GUI process and avoiding duplicate model downloads?
3. **True Minimum Memory Footprint:** Can `OmniVoice` run at < 7 GB (e.g., float16/quantized or CPU/MPS tuning), or is ~7 GB inherent to the model + audio tokenizer + framework overhead?

### 2.3 16 GB RAM Coexistence Risk & Options (`PROPOSED`)

If `OmniVoice` spikes to **7 GB RAM** during TTS synthesis while `qwen3.5:9b` (**7.6 GB**) + macOS (**~3.5 GB**) are resident, peak demand reaches **~18+ GB**, causing macOS swap thrashing. Candidate solutions:
- **Option 1 (Sequential Offload):** Use `qwen3:8b` (5.2 GB) or unload the LLM immediately after generating text before invoking `OmniVoice`—slowing back-to-back turns.
- **Option 2 (Dual-Tier TTS):** Use a lightweight low-RAM local TTS (< 300 MB) for instant confirmations/short replies, and invoke `OmniVoice` only for long-form reading or when memory headroom permits (`PROPOSED` to evaluate).
- **Option 3 (Direct Quantized Runtime):** Benchmark whether direct `OmniVoice` inference uses significantly less than 7 GB.

---

## 3. STT Candidate Comparison (`PROPOSED` Benchmark Plan)

- **Speed & Low Memory Champion:** `Parakeet TDT 0.6B v3 INT8` (ONNX, 660 MB) or `Faster-Whisper Base` (141 MB).
- **Accuracy / Heavy Multilingual:** `Faster-Whisper Large V3 Turbo` (1.5 GB) — switchable when user speaks non-English or technical domain vocabulary where Base/Parakeet struggles.
- **Battery Saver:** `Whisper Tiny INT8 ONNX`.

---

## 4. Related Documentation

- [VOICE_ARCHITECTURE.md](./VOICE_ARCHITECTURE.md) — Voice Engine subsystem design.
- [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) — Combined LLM + Voice model registry.
- [MODEL_BENCHMARKING_AND_EVALUATION.md](../12_Local_Infrastructure/MODEL_BENCHMARKING_AND_EVALUATION.md) — Standardized WER, TTFB, and peak-RAM benchmark protocol.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — Preventing 16 GB memory exhaustion.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-11` and `OQ-12`.
