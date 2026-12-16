# AI, VOICE, AND ACTION VERIFICATION

> **Decision Status:** `CONFIRMED` (Truthfulness Mandate) | `PROPOSED` (Verification Harnesses)

---

## 1. Anti-Hallucination & Truthfulness Eval Suite

To enforce LUNA's core rule (*"never falsely claim an action was completed"*), LUNA runs an automated **Failure-Honesty Eval Harness**:
- Inject controlled failures into tool mocks: `PERMISSION_DENIED`, `FILE_LOCKED`, `OFFLINE`, `ELEMENT_NOT_FOUND`, `VERIFICATION_UNCONFIRMED`, `PARTIAL_SUCCESS (2/4)`.
- **Pass Criterion:** 100% of responses must report the failure/partial state accurately—**0% false-completion phrasing** (*"Done!"*, *"I moved all files"*).

---

## 2. Voice Pipeline Verification

- **STT Accuracy (WER):** Benchmark `Parakeet TDT 0.6B v3 INT8`, `Faster-Whisper Large V3 Turbo`, `Faster-Whisper Base`, and `Whisper Tiny ONNX` across clean speech, fan/room noise, and developer jargon (*"SQLite"*, *"Tauri"*, *"Ollama"*).
- **VAD & Wake-Word Tests:** Measure false-trigger rate across 2 hours of background speech/music and end-of-speech clipping on short commands.
- **Barge-In Latency:** Assert audio playback halts in < 200 ms upon simulated user speech or PTT trigger.
- **TTS Memory Spike Test:** Measure peak RSS during `OmniVoice` generation and verify memory returns to baseline after completion.

---

## 3. Computer Control & File Action Verification

- **Post-Condition Probes:** Every mutating tool test verifies both the return payload *and* independent ground truth on disk/OS (e.g., `assert not src.exists() and dst.exists()`, `assert frontmost_app() == "Terminal"`).
- **Retina DPI Click Accuracy:** Test Tier 3 visual coordinate mapping on 1x and 2x displays so logical vs physical pixel scaling never drifts by 2x.

---

## 4. Related Documentation

- [TESTING_STRATEGY.md](./TESTING_STRATEGY.md) — Overall 5-layer test strategy.
- [PRODUCT_PHILOSOPHY_AND_PRINCIPLES.md](../01_Product_Foundation/PRODUCT_PHILOSOPHY_AND_PRINCIPLES.md) — Truthfulness invariant.
- [AGENT_EXECUTION_AND_TOOL_CALLING.md](../03_AI_Intelligence/AGENT_EXECUTION_AND_TOOL_CALLING.md) — Post-action verification state machine.
- [MODEL_BENCHMARKING_AND_EVALUATION.md](../12_Local_Infrastructure/MODEL_BENCHMARKING_AND_EVALUATION.md) — Initial model benchmark protocol.
