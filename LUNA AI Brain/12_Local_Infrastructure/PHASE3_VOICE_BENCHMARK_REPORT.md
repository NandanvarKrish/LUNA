# PHASE 3 VOICE BENCHMARK REPORT (`OQ-11` / `OQ-12`)

> **Date:** 2026-12-18 | **Hardware:** Apple MacBook Air **M5** (`arm64`, 16 GB Unified Memory, 512 GB SSD, macOS 27.0.1)  
> **Environment:** Isolated `sidecar/.venv-voice-bench` (Python `3.12.14`) | **Offline Lock:** `ON` (`HF_HUB_OFFLINE=1`, `local_files_only=True`)  
> **Scope:** Empirical benchmarking of cached local STT (`OQ-12`) and TTS (`OQ-11`) models. **Zero production code modified, zero production manifests changed, zero models downloaded.**

---

## 1. Executive Summary

1. **`OQ-12` (STT) Empirically Benchmarked (`VERIFIED`):** All three cached STT models ran offline on the `sherpa-onnx-whisper-tiny/test_wavs/` dataset (`0.wav`, `1.wav`, `8k.wav`; `28.165 s` total audio with ground-truth `trans.txt`):
   - **Best Overall STT (`Parakeet TDT 0.6B v3 INT8`):** **`2.60%` WER**, **`0.0248` warm RTF** (~40.3x real-time), `0.77 s` cold start, `1,976.98 MB` peak RSS (`sherpa-onnx` 2.0.4 CPU).
   - **Best Lightweight / Low-RAM Fallback (`Faster-Whisper Base`):** **`5.19%` WER**, **`0.0201` warm RTF** on MPS float16 (`393.95 MB` peak RSS) / `0.0361` warm RTF on CPU int8 (`474.91 MB` peak RSS).
   - **Heavy Multilingual Candidate (`Faster-Whisper Large V3 Turbo`):** **`3.90%` WER**, `0.1520` warm RTF on MPS float16 (`2,321.86 MB` peak RSS) / `0.5066` warm RTF on CPU int8 (`2,150.78 MB` peak RSS).
   - **Compatibility Bug Discovered:** `faster-whisper` `1.2.1` fails when given a file path alongside `av` `19.1.0` (`TypeError: open() got an unexpected keyword argument 'metadata_errors'`). Passing pre-decoded `float32` 16 kHz PCM arrays bypasses `av.open` cleanly.
2. **`OQ-11` (TTS) Empirically Benchmarked (`VERIFIED`):** Direct local `OmniVoice` (`omnivoice` `0.2.1`, Apache-2.0) ran offline on Apple M5 (`mps`, `float16`) using the cached `models--k2-fsa--OmniVoice` snapshot:
   - **`load_s`:** `1.59 s` | **Cold generation (`3.40 s` audio):** `2.24 s` (`RTF = 0.6577`) | **Warm generation (`3.35 s` audio):** `1.22 s` (**`RTF = 0.3631`**, ~2.75x real-time).
   - **Memory Footprint:** `1,344.41–1,572.72 MB` peak CPU RSS + `1,248.69 MB` MPS driver allocation (~`2.82 GB` combined), far below VoiceStudio's ~7 GB app footprint. However, `926.61 MB` CPU RSS remains retained after `del model` + `torch.mps.empty_cache()`, favoring a short-lived worker subprocess if strict memory reclamation is required.
   - **macOS `say` / `AVSpeechSynthesizer` Fallback:** `0.99 s` wall-clock latency, `32.4 MB` max RSS (`14.0 MB` peak footprint), `185` built-in voices, zero downloads, zero extra licensing.

---

## 2. Isolated Environment & Installed Dependencies

- **Venv Path:** `sidecar/.venv-voice-bench` (`/opt/homebrew/bin/python3.12`, Python `3.12.14`)
- **Production Isolation:** System Python, Homebrew Python, `sidecar/` production code, `Cargo.toml`, and `package.json` remain untouched.
- **Installed Packages:**
  - STT & Metrics: `sherpa-onnx==2.0.4`, `sherpa-onnx-core==2.0.4`, `faster-whisper==1.2.1`, `ctranslate2==4.9.3`, `onnxruntime==1.32.0`, `jiwer==4.0.0`, `av==19.1.0`, `numpy==2.5.5`, `huggingface-hub==2.8.0`
  - TTS (`OmniVoice`): `omnivoice==0.2.1`, `torch==2.16.0`, `torchaudio==2.11.1`, `transformers==5.27.1`, `accelerate==1.16.0`, `safetensors==0.8.0`, `librosa==1.0.1`, `soundfile==0.14.0`, `psutil==7.2.2`

---

## 3. `OQ-12` STT Comparison Table (`VERIFIED` Offline Measurements)

**Dataset:** `~/.cache/huggingface/hub/models--csukuangfj--sherpa-onnx-whisper-tiny/snapshots/65176e2deb88badc814a94058666cadccc29b61c/test_wavs/` (`0.wav` 6.62 s @ 16 kHz, `1.wav` 16.71 s @ 16 kHz, `8k.wav` 4.83 s @ 8 kHz; `28.165 s` total) with ground-truth `trans.txt` (77 normalized words).

| Candidate | Backend / Compute | Load (s) | Cold 1st Inf (s) | Cold Total (s) | Warm Total (s) | Warm RTF | Normalized WER | Peak RSS (MB) | License |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| **`Parakeet TDT 0.6B v3 INT8`** | `sherpa-onnx` CPU (`int8`, 4 threads) | `0.6023` | `0.1673` | `0.7696` | `0.6981` | **`0.0248`** | **`0.0260` (2.60%)** | `1,976.98` | Verify upstream (no `LICENSE` in snapshot) |
| **`Faster-Whisper Base`** | `ctranslate2` CPU (`int8`, 4 threads) | `0.1095` | `0.4755` | `0.5850` | `1.0157` | `0.0361` | `0.0519` (5.19%) | `474.91` | **MIT** |
| **`Faster-Whisper Base`** | `ctranslate2` MPS (`float16`, exp.) | `0.1042` | `1.1925` | `1.2967` | **`0.5662`** | **`0.0201`** | `0.0519` (5.19%) | **`393.95`** | **MIT** |
| **`Faster-Whisper Large V3 Turbo`** | `ctranslate2` CPU (`int8`, 4 threads) | `1.0455` | `4.9063` | `5.9518` | `14.2679` | `0.5066` | `0.0390` (3.90%) | `2,150.78` | **MIT** |
| **`Faster-Whisper Large V3 Turbo`** | `ctranslate2` MPS (`float16`, exp.) | `0.5331` | `1.7598` | `2.2929` | `4.2801` | `0.1520` | `0.0390` (3.90%) | `2,321.86` | **MIT** |

---

## 4. `OQ-11` TTS Comparison Table (`VERIFIED` + Candidate Availability)

**Prompt:** `"Hello, this is LUNA local voice synthesis benchmark."`

| Candidate | Runtime / Device | Load (s) | Cold Gen (s) | Warm Gen (s) | Audio Dur (s) | Warm RTF | Peak CPU RSS / MPS (MB) | License / Availability |
|---|---|---:|---:|---:|---:|---:|---|---|
| **`OmniVoice` (Direct)** | `omnivoice` 0.2.1 (`mps`, `float16`) | `1.5883` | `2.2361` (`RTF 0.6577`) | `1.2165` | `3.35` | **`0.3631`** | `1,344–1,573` RSS + `1,249` MPS (`~2,821` combined) | Model/Pkg: **Apache-2.0**; `audio_tokenizer`: **Boson Higgs Audio 2 Community License** |
| **macOS `say` / `AVSpeechSynthesizer`** | Native macOS Speech (`Samantha`) | N/A | `0.99` (wall) | N/A | ~`2.8` (est.) | < `0.40` | **`32.4` max RSS** (`14.0` peak footprint) | Built-in macOS (`185` voices), zero downloads |
| **`VoiceStudio.app`** | External GUI / `voicestudio_cli` v0.6.1 | N/A | `88.77–117.94` (2026-12-17 log) | N/A | Multi-call | N/A | ~7 GB reported | **`AGPLv3`** (do **not** bundle in MIT LUNA); `omnivoice-tts-darwin-arm64` fails on `@rpath/libggml.0.dylib` |
| **`Kokoro` (`kokoro==0.9.4`)** | PyPI available | — | — | — | — | — | — | **Not benchmarked** (no cached weights in `~/.cache/huggingface/hub/`) |
| **`Piper` (`piper-tts==1.9.2`)** | PyPI available | — | — | — | — | — | — | **Not benchmarked** (no cached voice `.onnx` weights) |

---

## 5. Compatibility, Licensing & Remaining Blockers

1. **`faster-whisper` + `av` `19.1.0` File-Decode Bug:** Calling `model.transcribe(path_str)` raises `TypeError: open() got an unexpected keyword argument 'metadata_errors'`. LUNA's audio pipeline should pass pre-decoded 16 kHz `float32` PCM numpy arrays (or pin `av<19`).
2. **`OmniVoice` Memory Reclamation:** After `del model`, `gc.collect()`, and `torch.mps.empty_cache()`, `926.61 MB` CPU RSS remained retained in the Python process. Running `OmniVoice` in a dedicated/reapable worker subprocess prevents persistent RAM bloat alongside Ollama LLMs.
3. **Licensing Constraints:**
   - `VoiceStudio.app` is **`AGPLv3`** — ruled out for bundling inside MIT LUNA.
   - `OmniVoice/audio_tokenizer` carries the **`Boson Higgs Audio 2 Community License`** (Llama 3 derived) — requires owner legal/distribution review (keeping weights user-cached rather than bundled in `.dmg` avoids redistribution).
   - `Parakeet TDT 0.6B v3 INT8` snapshot lacks a `LICENSE` file — confirm upstream NVIDIA/NeMo CC-BY-4.0 / Apache-2.0 terms before Phase 3 shipping.
4. **Remaining Gates (`OQ-11` & `OQ-12` Stay `OPEN`):**
   - Owner sign-off on primary/fallback STT (`Parakeet` + `Faster-Whisper Base`) and TTS (`OmniVoice` direct + macOS `AVSpeechSynthesizer`, or evaluating `Kokoro`/`Piper` if a < 300 MB neural TTS is desired).
   - Expanded conversational/noisy microphone WER testing (beyond the 3-file literary `test_wavs/` sample) and VAD/wake-word (`Silero VAD` / `openWakeWord`) latency checks.

---

## 6. Reproducible Benchmark Commands

```bash
# STT (Parakeet / Faster-Whisper) — Offline
HF_HUB_OFFLINE=1 sidecar/.venv-voice-bench/bin/python -c "..." # passes pre-decoded 16kHz float32 PCM to sherpa_onnx / faster_whisper

# TTS (OmniVoice direct MPS float16) — Offline
HF_HUB_OFFLINE=1 sidecar/.venv-voice-bench/bin/python -c "from omnivoice import OmniVoice; ..."
```

---

## 7. Related Documentation

- [PHASE3_VOICE_SPIKE_REPORT.md](./PHASE3_VOICE_SPIKE_REPORT.md) — Prior cache SHA-256 & license audit.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-11` and `OQ-12` status.
- [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) — Voice asset inventory.
- [VOICE_ARCHITECTURE.md](../04_Voice_Intelligence/VOICE_ARCHITECTURE.md) — Deferred Phase 3 Voice architecture.
