# APPLE M5 BENCHMARK RESULTS

> **Date:** 2026-12-18 | **Machine:** MacBook Air M5 (16 GB Unified Memory, macOS 27.0.1) | **Context:** `num_ctx = 4096`, `temperature = 0.1`  
> **Baseline System Free Memory:** `67%` (`memory_pressure`)

---

## 1. Local Ollama Models — Sequential Measured Results

| Model | Mode / Task | Load (s) | TTFT (s) | Total (s) | Eval Tokens | Speed (tok/s) | Ollama Size (GB) | Free RAM Before → During → After | Output Quality |
|---|---|---:|---:|---:|---:|---:|---:|---|---|
| **`qwen3.5:9b`** | JSON tool call (`think=default`) | 4.610 | 52.711 | 54.384 | 1651 | 33.62 | 7.26 | 67% → **19%** → 64% | Valid JSON, exact args |
| **`qwen3.5:9b`** | JSON tool call (`think=false`, cold) | 5.710 | 6.657 | 9.867 | 67 | 20.36 | 7.26 | *(same config)* | Valid JSON, exact args |
| **`qwen3.5:9b`** | JSON tool call (`think=false`, warm) | — | **0.185** | 3.602 | 67 | — | 7.26 | *(warm)* | Valid JSON, exact args |
| **`qwen3:8b`** | JSON tool call (`think=default`) | 2.296 | 48.368 | 50.625 | 1031 | 21.44 | 4.73 | 64% → **44%** → 79% | Valid JSON, exact args |
| **`qwen3:8b`** | JSON tool call (`think=false`, cold) | 2.047 | 2.291 | 6.631 | 61 | 14.06 | 4.73 | *(same config)* | Valid JSON, exact args |
| **`qwen3:8b`** | JSON tool call (`think=false`, warm) | — | **0.055** | 3.096 | 61 | — | 4.73 | *(warm)* | Valid JSON, exact args |
| **`qwen2.5-coder:7b`** | Python `safe_resolve` | 1.540 | **1.752** | 10.037 | 193 | 23.30 | 4.43 | 79% → **46%** → 77% | Clean `pathlib` + `is_relative_to` |
| **`qwen3-vl:4b`** | Terminal PNG VQA (`think=default`) | 1.782 | 13.765 | 16.796 | 238 | 27.19 | 3.46 | 77% → **48%** → 69% | 100% accurate error, file, line, buttons |
| **`glm-ocr:latest`** | Terminal PNG OCR | 1.023 | **1.732** | **2.677** | 82 | **87.04** | **1.69** | 69% → **48%** → 69% | Very fast; minor typos (`sqlite3.0 operational Error`) |

---

## 2. Local Voice Models & VoiceStudio — Measured vs Unavailable

| Asset / Runtime | Availability (`VERIFIED`) | Measured Result | Status |
|---|---|---|---|
| `Parakeet TDT 0.6B v3 INT8` (`sherpa-onnx` cache) | Snapshot + `test_wavs/` on disk (660 MB) | Not executed (`sherpa_onnx` / `onnxruntime` not installed) | **Unavailable (`OQ-12` Open)** |
| `Faster-Whisper Large V3 Turbo` (1.5 GB) & `Base` (141 MB) | Snapshots on disk | Not executed (`faster_whisper` not installed) | **Unavailable (`OQ-12` Open)** |
| `OmniVoice` (`k2-fsa/OmniVoice`, 3.1 GB cache) | Snapshot on disk; `omnivoice-tts-darwin-arm64` binary present | Binary failed to launch (`@rpath/libggml.0.dylib` missing); historical `omnivoice.log` shows 88.8–117.9 s renders | **Unavailable (`OQ-11` Open)** |
| `VoiceStudio` (`/Applications/VoiceStudio.app`) | CLI v0.6.1 + FastAPI + MCP present; app not running | `voicestudio status` returned `running: false`; live synthesis not run | **Partial Inspection (`OQ-11` Open)** |

---

## 3. Related Documentation

- [APPLE_M5_BENCHMARK_REPORT.md](./APPLE_M5_BENCHMARK_REPORT.md) — Full analysis & routing recommendations.
- [APPLE_M5_BENCHMARK_LIMITATIONS.md](./APPLE_M5_BENCHMARK_LIMITATIONS.md) — Detailed caveats and missing test coverage.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-10`, `OQ-11`, `OQ-12`, `OQ-15`.
