# APPLE M5 BENCHMARK REPORT (READ-ONLY SPIKE)

> **Execution Date:** 2026-12-18  
> **Hardware Verified:** Apple MacBook Air **M5** (`arm64`, 10 CPU cores), **16 GB Unified Memory**, **512 GB SSD** (`236 Gi` free), **macOS 27.0.1**  
> **Scope:** Strictly read-only, offline, sequential evaluation of existing local Ollama models and inspection of local Voice / VoiceStudio assets. **Zero packages installed, zero models downloaded, zero `:cloud` models used.**

---

## 1. Executive Summary

All **5 local Ollama models** (`qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest`) were benchmarked sequentially on the target Apple M5 16 GB machine using `ollama serve` (`127.0.0.1:11434`, `num_ctx: 4096`), unloading each model cleanly (`keep_alive: 0`) before loading the next.

### Key Empirical Findings
1. **Thinking Mode Latency Trap (`qwen3.5:9b`, `qwen3:8b`, `qwen3-vl:4b`):** With default thinking enabled, Ollama spent hundreds to thousands of hidden thinking tokens before emitting the first visible `response` token—causing **52.71 s** TTFT on `qwen3.5:9b`, **48.37 s** on `qwen3:8b`, and **13.77 s** on `qwen3-vl:4b`. Passing **`think: false`** dropped warm TTFT to **185 ms** (`qwen3.5:9b`) and **55 ms** (`qwen3:8b`) while preserving valid JSON tool-call output!
2. **16 GB Memory Pressure Reality (`qwen3.5:9b` vs `qwen3:8b`):** `qwen3.5:9b` (`7.26 GB` in Ollama) dropped system-wide free memory from **67% down to 19%** solo. By contrast, `qwen3:8b` (`4.73 GB`) kept free memory at **44%**, and `qwen2.5-coder:7b` (`4.43 GB`) kept free memory at **46%**.
3. **Coding Winner:** `qwen2.5-coder:7b` (`4.43 GB`, non-thinking) delivered **1.75 s** cold TTFT, **23.30 tok/s**, and clean, secure `pathlib` code (`safe_resolve`).
4. **Vision vs OCR Complementary Pair:** `qwen3-vl:4b` (`3.46 GB`, **48%** free RAM during run) gave **100% accurate** error/file/line/button extraction on the synthetic terminal PNG, while `glm-ocr:latest` (`1.69 GB`) was ultra-fast (**2.68 s** total, **87.04 tok/s**) with minor character errors (`sqlite3.0 operational Error`).
5. **Voice Models (Unavailable for Live Execution):** Live STT/TTS benchmarks could **not** be executed because no Python ML/audio packages (`faster_whisper`, `sherpa_onnx`, `onnxruntime`, `torch`, `sounddevice`) are installed in system/Homebrew Python, VoiceStudio was not running, and VoiceStudio's standalone `omnivoice-tts-darwin-arm64` binary failed to launch due to a hardcoded `@rpath/libggml.0.dylib` build path.

---

## 2. Detailed Ollama Model Analysis

### 2.1 General Intelligence: `qwen3.5:9b` vs `qwen3:8b`
- **`qwen3.5:9b` (`7.26 GB` VRAM):** Strongest reasoning/JSON quality (`"*2025*.pdf"` glob, clean `dry_run: true`), fast generation (`33.62 tok/s` thinking / `20.36 tok/s` `think=False`), **but** cold load took `4.61–5.71 s` and drove system free memory down to **19%** (`mem_free_during_pct: 19%`) even with zero other models loaded.
- **`qwen3:8b` (`4.73 GB` VRAM):** Produced valid JSON (`"2025*.pdf"`, `dry_run: true`), loaded twice as fast (`2.05–2.30 s`), achieved **55 ms** warm TTFT (`think=False`), and left **44%** system free memory—making it **far safer as the everyday interactive default** on 16 GB RAM, while reserving `qwen3.5:9b` for heavy solo reasoning turns.

### 2.2 Coding: `qwen2.5-coder:7b`
- **`4.43 GB` VRAM**, cold load **`1.54 s`**, TTFT **`1.752 s`**, **`23.30 tok/s`**, system free memory **`46%`**.
- Output quality: Produced clean, idiomatic Python using `Path.resolve()` and `is_relative_to(base)` raising `ValueError` on traversal. **Clear best candidate for coding.**

### 2.3 Vision & OCR: `qwen3-vl:4b` vs `glm-ocr:latest`
- **`qwen3-vl:4b` (`3.46 GB` VRAM):** `1.78 s` load, `13.77 s` TTFT (thinking enabled), `16.80 s` total, `27.19 tok/s`, **48%** free memory. **Zero errors** on exact exception name, file path, line 42, function `query_fts`, and all 3 action buttons.
- **`glm-ocr:latest` (`1.69 GB` VRAM):** `1.02 s` load, **`1.73 s` TTFT**, **`2.68 s` total**, **`87.04 tok/s`**, **48%** free memory. Minor OCR artifacts (`sqlite3.0 operational Error`, dropped comma in `(query,)`).
- **Recommendation:** Use `qwen3-vl:4b` when exact code/UI accuracy matters and `glm-ocr:latest` for ultra-fast, low-memory (`1.69 GB`) bulk document/page OCR.

---

## 3. Voice & VoiceStudio Findings (`VERIFIED` Inspection, Live Runs `UNAVAILABLE`)

1. **VoiceStudio CLI & API Discovery:** `/Applications/VoiceStudio.app` (`voicestudio_cli` v0.6.1) exposes a CLI (`speak`, `dictation`, `engines`, `models`, `status`, `--json`), local HTTP API (`--url`), and `mcp_server.py`—**only while the VoiceStudio desktop app is running**.
2. **Historical Render Logs (`omnivoice.log`, 2026-12-17):** Confirmed `POST /generate` synthesis traces taking **88.77 s – 117.94 s** (2–3 synthesis calls) and reaping idle sidecars after **320 s**.
3. **Standalone Binary Block:** `/Applications/VoiceStudio.app/Contents/Resources/bin/omnivoice-tts-darwin-arm64` and `tts-server-darwin-arm64` failed with `dyld: Library not loaded: @rpath/libggml.0.dylib` (referencing a build-machine `/var/folders/.../T/omnivoice-cpp-build...` path).
4. **STT Caches:** `test_wavs/` (`en.wav`, `fr.wav`, `es.wav`, `de.wav`, `0.wav`, `1.wav`, `8k.wav`) exist on disk, but no Python `sherpa_onnx` or `faster_whisper` runtime is installed to execute them without violating the no-package-install constraint.

---

## 4. Concurrency & Memory Architecture Recommendation

Based on measured Apple M5 16 GB data (baseline free memory **67%**):
- **`qwen3.5:9b` (`7.26 GB`, `19%` free RAM during inference) MUST run strictly solo**—never co-loaded with `qwen3-vl:4b` (`3.46 GB`) or heavy TTS.
- **`qwen3:8b` (`4.73 GB`) or `qwen2.5-coder:7b` (`4.43 GB`)** leave **44–46%** free memory, providing safe headroom for lightweight STT (`Parakeet` 660 MB / `Whisper Base` 141 MB) or `glm-ocr` (`1.69 GB`)—consistent with the **1–2 model concurrency cap (`DEC-010`)**.
- **Mandatory Ollama Flag for Interactive Turns:** LUNA's `ModelRuntime` Ollama adapter must default to **`think: false`** (or explicit low-thinking toggle) for interactive voice/tool-calling turns to avoid 48–53 s TTFT delays.

---

## 5. Related Documentation

- [APPLE_M5_BENCHMARK_RESULTS.md](./APPLE_M5_BENCHMARK_RESULTS.md) — Concise measured results tables.
- [APPLE_M5_BENCHMARK_LIMITATIONS.md](./APPLE_M5_BENCHMARK_LIMITATIONS.md) — Unavailable tests, caveats, and unverified items.
- [OQ10_TOOL_CALLING_BENCHMARK_REPORT.md](./OQ10_TOOL_CALLING_BENCHMARK_REPORT.md) — 32-case tool-calling evaluation (`qwen3:8b` vs `qwen2.5-coder:7b`).
- [LOCAL_AI_MODELS.md](./LOCAL_AI_MODELS.md) — Full local model inventory.
- [RESOURCE_MANAGEMENT.md](./RESOURCE_MANAGEMENT.md) — 16 GB unified memory governance.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-10`, `OQ-11`, `OQ-12`, `OQ-15` status.
