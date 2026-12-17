# PHASE 3 VOICE GATE REVIEW (`DEC-026` / `OQ-11` / `OQ-12`)

> **Date:** 2026-12-18 | **Status:** `CONFIRMED` (Owner Runtime Selections via `DEC-026`) / `OPEN` (Redistribution & Pre-Implementation Validation Gates: `OQ-11`, `OQ-12`)  
> **Scope:** Owner voice-stack decision recording, upstream license verification, pre-implementation VAD/wake-word/noisy-mic gate evaluation, and Phase 3 implementation readiness assessment. **Zero production code modified, Offline Lock = `ON`.**

---

## 1. Recorded Owner Voice Stack Selections (`DEC-026`)

Based on empirical Apple M5 benchmarks in [PHASE3_VOICE_BENCHMARK_REPORT.md](./PHASE3_VOICE_BENCHMARK_REPORT.md):

| Pipeline | Role | Selected Candidate | Empirical M5 Evidence (`2026-12-18`) | Explicit Licensing & Redistribution Status |
|---|---|---|---|---|
| **STT** | **Primary** | **`Parakeet TDT 0.6B v3 INT8`** (`sherpa-onnx`) | `2.60%` WER, `0.0248` warm RTF, `0.77 s` cold start, `1,976.98 MB` peak RSS | Upstream weights: **CC BY 4.0** (NVIDIA); `sherpa-onnx` export: **Apache-2.0**. **Redistribution blocked** pending `CC BY 4.0` attribution/notice verification (local snapshot lacks `LICENSE`). |
| **STT** | **Fallback** | **`Faster-Whisper Base`** (`ctranslate2`) | `5.19%` WER, `0.0201` MPS / `0.0361` CPU RTF, `394–475 MB` peak RSS | **MIT** (`README.md` in snapshot). Safe for permissive distribution; pass pre-decoded 16 kHz `float32` PCM to avoid `av==19.1.0` `metadata_errors` bug. |
| **TTS** | **Primary** | **Direct `OmniVoice`** (isolated, reapable worker subprocess) | `1.59 s` load, `2.24 s` cold (`RTF 0.6577`), `1.22 s` warm (`RTF 0.3631`), `~2.82 GB` combined (`1,344–1,573 MB` RSS + `1,249 MB` MPS; `927 MB` retained until process exit) | `omnivoice` pkg/base weights: **Apache-2.0**; `audio_tokenizer/LICENSE`: **Boson Higgs Audio 2 Community License** (Meta Llama 3 derived). **Redistribution blocked** pending legal/compliance review of Boson + Llama 3 terms. |
| **TTS** | **Fallback** | **macOS `AVSpeechSynthesizer`** (`say`) | `0.99 s` latency, `32.4 MB` max RSS (`14.0 MB` peak footprint), `185` built-in voices | Built-in macOS framework; zero downloads, zero third-party redistribution risk. |
| **TTS** | **Excluded** | **`VoiceStudio.app`** | `~7 GB` reported RAM; standalone `omnivoice-tts-darwin-arm64` fails on `@rpath/libggml.0.dylib` | **`AGPL-3.0-only`** (`LICENSE`, `pyproject.toml`). **Must NOT be bundled** into MIT-licensed LUNA. |

---

## 2. Authoritative Upstream License Verification Findings

1. **`nvidia/parakeet-tdt-0.6b-v3` (`csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8`):**
   - Upstream NVIDIA weights are licensed under **CC BY 4.0** (commercial & non-commercial use permitted with proper attribution to NVIDIA); `sherpa-onnx` export/runtime code is **Apache-2.0**.
   - **Blocker:** The local HF cache snapshot (`2bda32ec...`) omits a `LICENSE`/`NOTICE` file. Until LUNA either keeps weights user-downloaded (non-bundled) or packages verified `CC BY 4.0` attribution/notice files, **redistribution inside LUNA bundles remains blocked**.
2. **`k2-fsa/OmniVoice` & `audio_tokenizer/LICENSE`:**
   - Verified directly in `~/.cache/huggingface/hub/models--k2-fsa--OmniVoice/snapshots/c5fdb5cc.../audio_tokenizer/LICENSE` (**Boson Higgs Audio 2 Community License Agreement**, June 20, 2025, incorporating **Meta Llama 3 Community License**):
     - **Section 1.b.i:** Requires prominent UI/website/documentation notice (*"Built with Higgs Materials licensed from Boson AI USA, Inc... and Meta Llama 3 licensed under the Meta Llama 3 Community License..."*), plus `"Higgs Audio 2"` naming prefix if modified/fine-tuned weights are distributed.
     - **Section 1.b.iii:** Requires retaining Meta Llama 3 & Boson Higgs Audio 2 attribution notices.
     - **Section 2:** Imposes Additional Commercial Terms above annual active user thresholds.
   - **Blocker:** **Redistribution of `OmniVoice` weights remains blocked** pending formal owner/legal review of these obligations.
3. **`VoiceStudio.app`:** Confirmed **`AGPL-3.0-only`** — strictly excluded from LUNA bundling.
4. **`Faster-Whisper Base`:** Confirmed **`MIT`** — cleared for permissive use.

---

## 3. Pre-Implementation Gate Evaluation (Noisy-Mic STT, `Silero VAD`, `openWakeWord`)

1. **Conversational / Noisy-Microphone STT Testing — `REQUIRED BEFORE PRODUCTION LOCK`:**
   - Existing `OQ-12` benchmarks used 3 clean audiobook-style clips (`test_wavs/0.wav`, `1.wav`, `8k.wav`; 28.165 s). Real MacBook Air M5 desktop usage involves near-field mic noise, short 1–4 word commands, and technical terms. A targeted noisy/conversational mic evaluation comparing `Parakeet TDT 0.6B v3 INT8` vs `Faster-Whisper Base` is required before locking production VAD endpointing.
2. **`Silero VAD` & `openWakeWord` Benchmarking — `REQUIRED BEFORE WAKE-WORD LOOP`:**
   - `DEC-017` establishes **Wake-Word (`openWakeWord`) + Push-to-Talk** as default activation. Neither `Silero VAD` nor `openWakeWord` has been installed or benchmarked on M5 yet (idle CPU%, battery impact, wake-word `.onnx` asset availability, and false-trigger rate remain unmeasured).

---

## 4. `OQ-11` / `OQ-12` Status & Phase 3 Readiness Decision

- **`OQ-11` (`OPEN`):** Runtime selection recorded (`DEC-026`), but **remains `OPEN`** until `Boson Higgs Audio 2 Community License` compliance/redistribution rules are formally resolved.
- **`OQ-12` (`OPEN`):** Runtime selection recorded (`DEC-026`), but **remains `OPEN`** until `Parakeet` `CC BY 4.0` attribution packaging (or user-cached non-bundled policy) is finalized and conversational/noisy-mic STT validation completes.
- **Phase 3 Implementation Readiness Decision:** **HOLD / CONDITIONALLY GATED (`NOT READY FOR FULL PRODUCTION VOICE`).**
  - Phase 3 may **not** bundle `Parakeet` or `OmniVoice` weights or ship always-on wake-word audio loops until:
    1. Redistribution vs user-cached-only distribution policy is approved for `CC BY 4.0` (`Parakeet`) and `Boson Higgs Audio 2` (`OmniVoice`),
    2. `Silero VAD` + `openWakeWord` + noisy-mic STT validation is completed in `sidecar/.venv-voice-bench`, and
    3. `OQ-11` / `OQ-12` acceptance gates are formally satisfied.

---

## 5. Related Documentation

- [DECISION_LOG.md](../19_Decisions_and_Planning/DECISION_LOG.md) — `DEC-026` formal decision record.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-11`, `OQ-12`, `OQ-13` gate tracking.
- [PHASE3_VOICE_BENCHMARK_REPORT.md](./PHASE3_VOICE_BENCHMARK_REPORT.md) — Empirical Apple M5 STT/TTS measurements.
- [MASTER_PLAN.md](../MASTER_PLAN.md) — Authoritative project blueprint.
