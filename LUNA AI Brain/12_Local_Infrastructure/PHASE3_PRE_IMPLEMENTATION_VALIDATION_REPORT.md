# PHASE 3 PRE-IMPLEMENTATION VALIDATION REPORT

> **Date:** 2026-12-18 | **Hardware:** Apple MacBook Air **M5** (`arm64`, 16 GB Unified Memory, 512 GB SSD, macOS 27.0.1)  
> **Environment:** Isolated `sidecar/.venv-voice-bench` (Python `3.12.14`) | **Offline Lock:** `ON` (`HF_HUB_OFFLINE=1`, `local_files_only=True`)  
> **Approved Stack (`DEC-026`):** Primary STT = `Parakeet TDT 0.6B v3 INT8`, Fallback STT = `Faster-Whisper Base`; Primary TTS = Direct `OmniVoice` (reapable subprocess), Fallback TTS = macOS `AVSpeechSynthesizer` / `say`; `VoiceStudio.app` (`AGPL-3.0-only`) excluded.  
> **Constraints:** Zero production code modified, zero packages installed, zero models downloaded. `OQ-11` and `OQ-12` remain `OPEN`.

---

## 1. Executive Summary

1. **Synthetic Noise Stress & Stability (`VERIFIED`):** Using the cached `sherpa-onnx-whisper-tiny/test_wavs/` dataset (`28.165 s`, `77` normalized words) with deterministic additive white Gaussian noise (AWGN, `seed=42`) and a 10-iteration stability loop on `0.wav`:
   - **`Parakeet TDT 0.6B v3 INT8`** maintained `2.60%` clean WER, `1.30%` at `+15 dB SNR`, and `6.49%` at `+5 dB SNR` (`0.0276–0.0300` RTF) with zero memory leak across 10 runs (`rss_delta = -136.28 MB`, `peak_rss = 1,852.92 MB`).
   - **`Faster-Whisper Base`** maintained `5.19%` clean WER, `6.49%–7.79%` at `+15 dB SNR`, and `9.09%–11.69%` at `+5 dB SNR` (`0.0206` MPS / `0.0384` CPU RTF) with < `1 MB` RSS drift across 10 runs (`397.86 MB` MPS / `483.17 MB` CPU peak RSS).
2. **Real Conversational / Noisy-Mic STT (`UNVERIFIED` — Dataset Blocker):** No conversational or real microphone-recorded dataset exists in the local cache (`~/.cache/huggingface/hub/` contains only 7 literary/sample WAVs, and only 3 have `trans.txt`). Synthetic AWGN is **not** a substitute for real near-field mic speech, room reverb, or short desktop voice commands.
3. **`Silero VAD` & `openWakeWord` (`UNVERIFIED` — Asset & Package Blocker):** Neither `silero_vad`, `openwakeword`, nor `webrtcvad` is installed in `sidecar/.venv-voice-bench`, and zero Silero VAD / openWakeWord `.onnx` or `.jit` weights exist locally. Endpointing latency, false-trigger rate, idle CPU%, and battery draw remain unmeasured.
4. **Distribution & Licensing Policy (`BLOCKED` Pending Legal/Owner Sign-Off):** Bundling `Parakeet` (`CC BY 4.0`) or `OmniVoice/audio_tokenizer` (`Boson Higgs Audio 2 Community License`) weights inside LUNA's `.dmg` triggers redistribution notice/attribution/commercial-threshold obligations and remains **blocked** pending formal legal/owner review.

---

## 2. Conversational & Noisy-Microphone STT Validation (`OQ-12`)

### 2.1 Executed Synthetic SNR Stress & 10x Stability Results

| Candidate | Clean WER (RTF) | +15 dB SNR WER (RTF) | +5 dB SNR WER (RTF) | 10x Latency Range (Mean) | 10x RSS Delta / Peak RSS |
|---|---|---|---|---|---|
| **`Parakeet TDT 0.6B v3 INT8`** (`sherpa-onnx` CPU) | `2.60%` (`0.0276`) | **`1.30%`** (`0.0294`) | **`6.49%`** (`0.0300`) | `0.1896–0.2334 s` (`0.2025 s`) | `-136.28 MB` / `1,852.92 MB` |
| **`Faster-Whisper Base`** (`ctranslate2` CPU `int8`) | `5.19%` (`0.0377`) | `6.49%` (`0.0388`) | `11.69%` (`0.0384`) | `0.3350–0.3628 s` (`0.3419 s`) | `+0.05 MB` / `483.17 MB` |
| **`Faster-Whisper Base`** (`ctranslate2` MPS `float16`) | `5.19%` (`0.0206`) | `7.79%` (`0.0206`) | `9.09%` (`0.0203`) | `0.1652–0.1766 s` (`0.1680 s`) | `+0.53 MB` / **`397.86 MB`** |

### 2.2 Unavailable Test & Blocker
- **Real Conversational / Noisy-Mic Dataset:** **Unavailable.** Only `0.wav`, `1.wav`, and `8k.wav` have `trans.txt` in `~/.cache/huggingface/hub/`. Required future test: capture or authorize a 20–50 utterance MacBook Air M5 microphone dataset (short commands, technical terms, fan/ambient noise) and benchmark both engines before locking production STT/VAD thresholds.

---

## 3. `Silero VAD` & `openWakeWord` Evaluation

| Component | Local Package Present | Local Weights Present | Status & Blockers | Target Conversational Parameters (Proposed, Unverified) |
|---|---|---|---|---|
| **`Silero VAD`** | `False` | None found in `~/.cache` or `VoiceStudio.app` | **UNVERIFIED** — blocked on installing `silero-vad` / caching `silero_vad.onnx` | `threshold=0.5`, `min_speech_duration_ms=250`, `min_silence_duration_ms=500–700`, `speech_pad_ms=150` |
| **`openWakeWord`** | `False` | None found in `~/.cache` or `VoiceStudio.app` | **UNVERIFIED** — blocked on installing `openwakeword` & downloading `.onnx` wake-word models | Measure idle CPU% (< 3% target), RSS (< 150 MB), detection latency (< 300 ms), and false-trigger rate/hour |

---

## 4. Model Distribution & Licensing Policy Review

| Strategy | Technical Feasibility | Legal / Licensing Implications (`DEC-026`) | Recommendation |
|---|---|---|---|
| **Option A: Bundle Weights Inside LUNA `.dmg`** | Increases installer by ~3.8 GB+ (`Parakeet` 640 MB + `OmniVoice` 3.1 GB) | Triggers redistribution obligations under **CC BY 4.0** (`Parakeet` missing `LICENSE`/`NOTICE` in snapshot) and **Boson Higgs Audio 2 Community License** (`OmniVoice` tokenizer: Meta Llama 3 terms, UI attribution, `Notice` files, commercial MAU/AAU thresholds) | **Blocked** pending formal legal review |
| **Option B: User-Managed Local Cache / Pull** | Reuses existing `~/.cache/huggingface/hub` on dev/power-user machines | Avoids binary weight redistribution by LUNA; still requires respecting UI/documentation attribution if product integrates `Higgs Materials` (requires legal verification) | **Safest interim path** for Phase 3 dev/testing |
| **Option C: Optional Separately Downloaded Model Packs** | Keeps core LUNA `.dmg` small (~100 MB) using `AVSpeechSynthesizer` + `Faster-Whisper Base` (`MIT`) | Core app ships purely permissive (`MIT` / built-in macOS); optional voice packs carry explicit license acceptance & `NOTICE` files | **Recommended long-term**, pending legal sign-off on Option C pack notices |

- **MIT / Apache-2.0 Components:** `Faster-Whisper Base` (`MIT`), `sherpa-onnx` (`Apache-2.0`), `omnivoice` Python package (`Apache-2.0`) — compatible with MIT LUNA when standard copyright/license notices are preserved.
- **`VoiceStudio.app` (`AGPL-3.0-only`):** Permanently excluded from LUNA bundling.
- **Items Requiring Formal Legal Review:** (1) Whether LUNA's UI/about page must display Boson + Meta Llama 3 attribution under Section 1.b.i even when `OmniVoice` weights are user-cached rather than bundled; (2) Section 2 commercial user thresholds; (3) exact `CC BY 4.0` attribution text for `Parakeet TDT 0.6B v3 INT8`.

---

## 5. Phase 3 Readiness Gate Checklist

| Gate | Requirement | Current Status | Evidence / Blocker |
|---|---|---|---|
| **1. Clean & Synthetic-Noise STT** | Reproducible WER, RTF, RSS, 10x stability | **Passed (Synthetic)** | `Parakeet` `2.60%` clean / `6.49%` +5 dB; `Faster-Whisper Base` `5.19%` clean / `9.09–11.69%` +5 dB |
| **2. Real Conversational / Noisy-Mic STT** | ≥ 20 desktop mic utterances (commands + ambient noise) | **BLOCKED (`OPEN`)** | No cached conversational/mic dataset locally |
| **3. `Silero VAD` Benchmark** | Endpointing latency, false-speech rate, CPU/RSS on M5 | **BLOCKED (`OPEN`)** | `silero_vad` not installed; weights not cached |
| **4. `openWakeWord` Benchmark** | Idle CPU/battery, RSS, wake latency, false triggers/hr | **BLOCKED (`OPEN`)** | `openwakeword` not installed; `.onnx` assets not cached |
| **5. TTS Reapable Subprocess & Fallback** | Verified RTF, RSS, and macOS fallback | **Passed (Benchmark)** | `OmniVoice` `0.3631` warm RTF (`~2.82 GB`); `say` `32.4 MB` RSS |
| **6. Licensing & Distribution Sign-Off** | Legal/owner approval of `CC BY 4.0` & `Boson Higgs Audio 2` | **BLOCKED (`OPEN`)** | Pending formal legal review & notice packaging |
| **7. 16 GB RAM Budget & Offline Lock** | `1–2` model cap (`DEC-010`) + `Offline Lock = ON` | **Passed (Design)** | Sequential LLM/TTS or `Faster-Whisper Base` (`398 MB`) fits within 16 GB |
| **8. Architecture Integration Tests** | Subprocess spawn/reap, IPC audio framing, Offline Lock tests | **Not Started** | Awaits Phase 3 implementation authorization after gates 2–4 & 6 pass |

**Overall Phase 3 Readiness Decision:** **CONDITIONALLY GATED — NOT READY FOR PRODUCTION IMPLEMENTATION.**

---

## 6. Related Documentation

- [PHASE3_VOICE_GATE_REVIEW.md](./PHASE3_VOICE_GATE_REVIEW.md) — `DEC-026` owner selections & license review.
- [PHASE3_VOICE_BENCHMARK_REPORT.md](./PHASE3_VOICE_BENCHMARK_REPORT.md) — Baseline STT/TTS M5 benchmarks.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-11`, `OQ-12`, `OQ-13`.
- [DEVELOPMENT_ROADMAP.md](../16_Development_Roadmap/DEVELOPMENT_ROADMAP.md) — Phase 3 status & gates.
