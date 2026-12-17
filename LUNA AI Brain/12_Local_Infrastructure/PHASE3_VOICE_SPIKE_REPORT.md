# PHASE 3 VOICE DEPENDENCY AND BENCHMARK SPIKE REPORT (`OQ-11` / `OQ-12`)

> **Date:** 2026-12-18 | **Hardware:** Apple MacBook Air **M5** (`arm64`, 16 GB Unified Memory, 512 GB SSD, macOS 27.0.1)  
> **Scope:** Strictly non-invasive research, cache integrity, dependency, license, and compatibility spike for **Deferred Phase 3: Local AI and Voice** (`DEC-025`). **Zero production code modified, zero packages installed, zero models downloaded, Offline Lock = ON.**

---

## 1. Executive Summary

1. **All 5 Cached Voice Snapshots Are Cryptographically Intact (`VERIFIED`):** Direct SHA-256 verification against Hugging Face LFS blob filenames passed (`sha256_match = True`) for `k2-fsa/OmniVoice`, `Parakeet TDT 0.6B v3 INT8`, `Faster-Whisper Base`, and `Faster-Whisper Large V3 Turbo`. All `.incomplete` files in `blobs/` are harmless leftover temp fragments alongside complete snapshots; zero broken symlinks exist.
2. **Critical Licensing Findings (`VERIFIED`):**
   - **`VoiceStudio.app`** is licensed under **`AGPLv3`** (`/Applications/VoiceStudio.app/Contents/Resources/LICENSE`)—incompatible with bundling inside MIT-licensed LUNA.
   - **`OmniVoice` (`audio_tokenizer/LICENSE`)** uses the **`Boson Higgs Audio 2 Community License`** (based on Meta Llama 3 Community License), not MIT/Apache.
   - **`Faster-Whisper Base` & `Large V3 Turbo`** are **`MIT`** licensed.
3. **Live STT/TTS Benchmarks Remain Unavailable (`BLOCKED` on Package Auth):** System Python (`3.15.1`) and Homebrew Python (`3.12.14`) lack `sherpa_onnx`, `faster_whisper`, `onnxruntime`, `torch`, and `sounddevice`; VoiceStudio is not running (`running: false`); and VoiceStudio's standalone `omnivoice-tts-darwin-arm64` binary fails with `dyld: Library not loaded: @rpath/libggml.0.dylib`. **No WER, RTF, or live TTS peak RAM numbers were fabricated.**
4. **`OQ-11` & `OQ-12` Remain `OPEN`:** Phase 3 is **not yet ready to begin** until an isolated voice venv (`sherpa-onnx`, `faster-whisper`, `onnxruntime`, `sounddevice`) is authorized for live M5 benchmarking.

---

## 2. Methodology & Reproducible Audit Commands

- **Cache & SHA-256 Integrity Check:** Inspected `~/.cache/huggingface/hub/` symlinks, `blobs/*.incomplete` fragments, `test_wavs/` WAV headers (`wave` stdlib), and computed streaming `hashlib.sha256` against each LFS blob filename.
- **Python Environment Probe:** Checked `importlib.util.find_spec(...)` on `/Library/Frameworks/Python.framework/Versions/3.15/bin/python3` and `/opt/homebrew/bin/python3.12`.
- **VoiceStudio Inspection:** Ran `/Applications/VoiceStudio.app/Contents/Resources/cli/voicestudio --json status`, tested `omnivoice-tts-darwin-arm64 --help`, and inspected `/Applications/VoiceStudio.app/Contents/Resources/LICENSE` and `~/Library/Application Support/OmniVoice/omnivoice.log`.

---

## 3. `OQ-11` Results — OmniVoice & VoiceStudio

| Attribute | Verified Finding | Status |
|---|---|---|
| **Model Weights (`k2-fsa/OmniVoice`)** | `model.safetensors` (`2336.83 MB`) + `audio_tokenizer/model.safetensors` (`768.34 MB`) both pass `sha256_match = True` | `VERIFIED` on Disk |
| **VoiceStudio App & API** | `/Applications/VoiceStudio.app` (`voicestudio_cli` v0.6.1) exposes CLI (`speak`, `dictation`, `status`), FastAPI HTTP (`POST /generate`), and `mcp_server.py` **only when VoiceStudio GUI is running** | `VERIFIED` |
| **Standalone Binary (`omnivoice-tts-darwin-arm64`)** | Fails to launch (`dyld: Library not loaded: @rpath/libggml.0.dylib` pointing to `/var/folders/.../omnivoice-cpp-build...`) | `VERIFIED` Failure |
| **Historical Render Traces (`omnivoice.log`)** | 2026-12-17 logs show `POST /generate` taking `88.77 s – 117.94 s` (2–3 synthesis calls) and reaping idle sidecar after `320 s` | `VERIFIED` Log |
| **Live Peak RAM & RTF** | Reported ~7 GB peak RAM during generation in owner brief; **not live-measured in this spike** | `UNVERIFIED` (`OQ-11` Open) |
| **Python Sidecar Compatibility** | Incompatible with current stdlib-only sidecar without installing `torch` / `transformers` / `omnivoice` runtime; AGPLv3 on `VoiceStudio.app` prevents bundling | `VERIFIED` Constraint |

---

## 4. `OQ-12` Results — Local STT Candidates

| Candidate | Disk Size | Snapshot & SHA-256 | Local Test WAVs | License | Live WER / Latency / RAM |
|---|---:|---|---|---|---|
| **`Parakeet TDT 0.6B v3 INT8`** | 640.14 MB | Intact (`encoder.int8.onnx` `sha256_match=True`, 0 broken symlinks) | `en.wav` (3.85s, 24kHz), `de.wav`, `es.wav`, `fr.wav` | No `LICENSE` in snapshot (verify upstream CC-BY-4.0 / Apache-2.0) | **Unavailable** (`sherpa_onnx` / `onnxruntime` not installed) |
| **`Faster-Whisper Base`** | 141.04 MB | Intact (`model.bin` `sha256_match=True`, 0 `.incomplete` blobs) | None in repo; can use `sherpa-onnx-whisper-tiny/test_wavs/` (16kHz) | **MIT** (`README.md`) | **Unavailable** (`faster_whisper` not installed) |
| **`Faster-Whisper Large V3 Turbo`** | 1546.54 MB | Intact (`model.bin` `sha256_match=True`) | None in repo | **MIT** (`README.md`) | **Unavailable** (`faster_whisper` not installed) |
| **`Whisper Tiny ONNX`** | 244.70 MB | Intact (0 broken symlinks) | `0.wav` (6.62s, 16kHz), `1.wav` (16.71s, 16kHz), `8k.wav` (4.83s, 8kHz) | Verify upstream | **Unavailable** (`sherpa_onnx` not installed) |

---

## 5. Compatibility, Licensing & 16 GB M5 Constraints

1. **AGPLv3 Risk (`VoiceStudio.app`):** LUNA is MIT-licensed. Do **not** embed or bundle VoiceStudio's backend inside LUNA; any VoiceStudio integration must be strictly optional external IPC to a user-installed app, or avoided via direct non-AGPL inference.
2. **Boson Higgs Audio 2 Community License (`OmniVoice` tokenizer):** Review commercial/redistribution terms before bundling `OmniVoice` weights; keeping `OmniVoice` user-cached (not redistributed inside LUNA's `.dmg`) is safest.
3. **16 GB M5 Coexistence:** With `qwen3:8b` (`4.73 GB` VRAM, `44%` free RAM), `Parakeet TDT INT8` (`~640 MB`) or `Faster-Whisper Base` (`~141 MB`) fits comfortably within the `1–2` model cap (`DEC-010`). `OmniVoice` (`~7 GB` reported peak) still requires sequential LLM unload or a lightweight < 300 MB TTS fallback.

---

## 6. Recommended Phase 3 Candidates & Exact Next Steps

- **Recommended STT Candidates (Pending Live Benchmark):** `Parakeet TDT 0.6B v3 INT8` (primary low-latency ONNX) + `Faster-Whisper Base` (MIT, 141 MB fallback).
- **Recommended TTS Strategy (Pending Live Benchmark):** Evaluate direct `OmniVoice` vs lightweight MIT/Apache fallback TTS (`Kokoro` / `Piper` / macOS `AVSpeechSynthesizer`) to avoid `AGPLv3` coupling and `~7 GB` RAM spikes.
- **Exact Next Steps to Unblock Phase 3:**
  1. Owner authorizes creating an **isolated benchmark venv** (`sidecar/.venv-voice-bench`) and installing `sherpa-onnx`, `faster-whisper`, `onnxruntime`, and `jiwer` (for WER).
  2. Run reproducible WER/RTF/peak-RSS benchmarks on `test_wavs/` (`0.wav`, `1.wav`, `en.wav`) with ground-truth transcripts.
  3. Measure live `OmniVoice` peak RSS & TTFA on Apple M5, and evaluate a lightweight MIT/Apache TTS fallback.
  4. Resolve `OQ-11` and `OQ-12` in [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) before writing Phase 3 production code.

---

## 7. Related Documentation

- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-11` & `OQ-12` status.
- [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) — Voice asset inventory.
- [VOICE_ARCHITECTURE.md](../04_Voice_Intelligence/VOICE_ARCHITECTURE.md) — Deferred Phase 3 Voice architecture.
- [APPLE_M5_BENCHMARK_REPORT.md](./APPLE_M5_BENCHMARK_REPORT.md) — LLM/VLM M5 benchmarks.
