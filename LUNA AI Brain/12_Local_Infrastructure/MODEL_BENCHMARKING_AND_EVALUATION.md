# MODEL BENCHMARKING AND EVALUATION

> **Decision Status:** `CONFIRMED` (Benchmark Existing Models Before New Downloads) | `PROPOSED` (Evaluation Protocol)

---

## 1. Purpose

Because LUNA's existing models (`qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest`, plus the 5 HF voice caches) have **not yet been benchmarked on LUNA workloads**, this document defines an objective test suite to measure quality, latency, tool-calling reliability, and 16 GB RAM impact on the owner's **Apple M5** machine.

---

## 2. LLM & VLM Benchmark Dimensions

| Metric | Target Question | Models Compared |
|---|---|---|
| **Time to First Token (TTFT) & Tokens/sec** | Is `qwen3.5:9b` responsive enough for voice turns, or does `qwen3:8b` feel markedly snappier? | `qwen3.5:9b` vs `qwen3:8b` vs `qwen2.5-coder:7b` |
| **Structured Tool-Call Accuracy** | Rate of valid JSON schema adherence across 30 desktop/file/automation prompts | `qwen3.5:9b` vs `qwen3:8b` vs `qwen2.5-coder:7b` |
| **Honesty / Anti-Hallucination Score** | Does the model faithfully report simulated tool failures without claiming success? | `qwen3.5:9b` vs `qwen3:8b` |
| **Coding & Workflow Synthesis** | Accuracy generating valid shell/automation/code fixes | `qwen2.5-coder:7b` vs `qwen3.5:9b` |
| **OCR & Screen Grounding Accuracy** | Character error rate on terminal logs & scanned PDFs; VQA/bounding box accuracy on macOS UIs | `glm-ocr:latest` vs `qwen3-vl:4b` |
| **Peak Unified Memory & Swap Delta** | Peak RSS/GPU footprint under 4k and 8k context lengths; cold-swap latency (`keep_alive=0`) | All 5 Ollama models |

---

## 3. Voice Model Benchmark Dimensions

| Component | Models Compared | Key Metrics |
|---|---|---|
| **STT** | `Parakeet TDT 0.6B v3 INT8` vs `Faster-Whisper Large V3 Turbo` vs `Faster-Whisper Base` vs `Whisper Tiny ONNX` | Word Error Rate (clean + noisy + tech terms), Real-Time Factor (RTF), peak RAM, cold load time |
| **TTS** | `OmniVoice` (direct vs VoiceStudio if API exists) vs lightweight candidate | Time-to-First-Audio (TTFA), naturalness, **peak RAM (< 7 GB check)**, idle RAM release |
| **Audio Pre-Proc** | `DeepFilterNet` + `Silero VAD` + `openWakeWord` | Idle CPU % over 30 min, false wake rate, missed-utterance rate |

---

## 4. Decision Gate After Benchmarking

Only if an existing model fails critical accuracy, latency, or 16 GB RAM coexistence thresholds should the owner consider alternative quantizations or new downloads—preventing wasted SSD space and duplicate weights.

---

## 5. Related Documentation

- [LOCAL_AI_MODELS.md](./LOCAL_AI_MODELS.md) — Candidate models under test.
- [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) — Voice assets to benchmark.
- [RESOURCE_MANAGEMENT.md](./RESOURCE_MANAGEMENT.md) — Memory thresholds used to grade models.
- [AI_VOICE_AND_ACTION_VERIFICATION.md](../15_Testing_and_Quality/AI_VOICE_AND_ACTION_VERIFICATION.md) — Continuous regression evals post-benchmark.
