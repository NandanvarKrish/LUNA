# PHASE 3 STAGE 1 VALIDATION REPORT — SILERO VAD

> **Date:** 2026-12-18 | **Hardware:** Apple MacBook Air **M5** (`arm64`, 16 GB Unified Memory, 512 GB SSD, macOS 27.0.1)  
> **Environment:** Isolated `sidecar/.venv-voice-bench` (Python `3.12.14`) | **Offline Lock:** `ON` (`HF_HUB_OFFLINE=1`)  
> **Scope:** Stage 1 authorized validation of `silero-vad==6.3` (`MIT`) on existing local WAVs + in-memory non-speech controls. **Zero microphone recording, zero `openwakeword` installation, zero production code/manifest changes, `DEC-026` preserved, `OQ-11`/`OQ-12` kept `OPEN`.**

---

## 1. Installation & Disk Footprint

- **Command:** `sidecar/.venv-voice-bench/bin/pip install silero-vad==6.3`
- **Installed Package:** `silero-vad==6.3` (`MIT` license); reused existing `onnxruntime==1.32.0` and `torch==2.16.0` inside `sidecar/.venv-voice-bench`.
- **Disk Footprint:** **`7.9 MB`** total (`silero_vad.onnx` `2.1 MB`, `silero_vad.jit` `2.1 MB`, `silero_vad_16k.safetensors` `1.2 MB`, `silero_vad_16k_op15.onnx` `1.2 MB`, `silero_vad_16k_sequence.onnx` `1.2 MB`).

---

## 2. Empirical Benchmark Results (`load_silero_vad(onnx=True)`)

- **Model Load Latency:** `0.6507 s` (`+22.83 MB` RSS delta; `245.91 MB` total process peak RSS).
- **Overall Processing RTF (`45.06 s` across 7 cached WAVs):** **`0.00229`** (`0.1033 s` total processing time, ~436x real-time).
- **Streaming 32 ms Chunk Latency (`512` samples @ `16 kHz`, `207` chunks on `0.wav`):**
  - Mean: **`0.0692 ms`** | p95: **`0.0691 ms`** | Max: **`0.3059 ms`**
  - Implied Continuous CPU Load: `0.0692 ms / 32 ms` ≈ **`0.22%` of 1 core** during real-time streaming.
- **10x Stability (`0.wav`):** `-11.0 MB` RSS delta (zero memory leak).

### 2.1 Cached Speech WAV Detection (`0` False Negatives)

| File | Sample Rate | Duration (s) | Detected Segments | Speech Duration (s) | Proc Time (ms) | RTF |
|---|---:|---:|---:|---:|---:|---:|
| `tiny/0.wav` | 16 kHz | `6.625` | `1` | `6.391` | `19.77` | `0.00298` |
| `tiny/1.wav` | 16 kHz | `16.715` | `1` | `16.513` | `38.11` | `0.00228` |
| `tiny/8k.wav` | 8 kHz | `4.825` | `1` | `4.527` | `7.03` | `0.00146` |
| `para/en.wav` | 16 kHz | `3.845` | `1` | `3.845` | `8.38` | `0.00218` |
| `para/de.wav` | 16 kHz | `2.752` | `1` | `2.752` | `6.13` | `0.00223` |
| `para/es.wav` | 16 kHz | `5.329` | `1` | `5.329` | `12.52` | `0.00235` |
| `para/fr.wav` | 16 kHz | `4.969` | `1` | `4.969` | `11.34` | `0.00228` |

### 2.2 Non-Speech False Positives & Noisy Speech Recall

- **Non-Speech Controls (`90 s` total):** `0` false segments on `30 s` silence, `0` false segments on `30 s` `-45 dBFS` AWGN, `0` false segments on `30 s` `-30 dBFS` AWGN.
- **Noisy Speech (`0.wav`, `1.wav`, `8k.wav`):** `3/3` detected at `+15 dB SNR` and `3/3` detected at `+5 dB SNR`.

---

## 3. Comparison Against STT Findings & Limitations

- **Pipeline Overhead:** `Silero VAD` (`0.00229` RTF, `+22.83 MB` RSS) adds negligible overhead ahead of `Parakeet TDT 0.6B v3 INT8` (`0.0248` RTF, `1,977 MB` RSS) or `Faster-Whisper Base` (`0.0201` MPS RTF, `394 MB` RSS), preventing empty/silence frames from triggering STT inference.
- **Limitations:** Tested on pre-recorded cached WAVs and synthetic AWGN rather than live M5 microphone speech with keyboard clicks, room reverb, or overlapping speech. Conversational endpointing tuning (`min_silence_duration_ms = 500–700 ms`) still requires Stage 2 microphone dataset validation.

---

## 4. Related Documentation

- [PHASE3_VALIDATION_AUTHORIZATION_PLAN.md](./PHASE3_VALIDATION_AUTHORIZATION_PLAN.md) — Stage 1–5 authorization tracker.
- [PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md](./PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md) — Full Phase 3 readiness checklist.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-11` and `OQ-12` status.
