# APPLE M5 BENCHMARK LIMITATIONS AND UNVERIFIED ITEMS

> **Date:** 2026-12-18 | **Purpose:** Explicitly document every unavailable test, measurement caveat, and unverified claim from the read-only Apple M5 benchmark spike.

---

## 1. Unavailable Benchmarks (Not Executed)

1. **Parakeet TDT 0.6B v3 INT8 (`OQ-12`):** `sherpa_onnx` and `onnxruntime` are not installed in system Python (`/Library/Frameworks/Python.framework/Versions/3.15/bin/python3`) or Homebrew Python (`/opt/homebrew/bin/python3.12`). Because installing packages was strictly prohibited, STT latency and WER could **not** be measured.
2. **Faster-Whisper Base & Large V3 Turbo (`OQ-12`):** `faster_whisper` is not installed; live transcription speed, peak RSS, and WER remain **unmeasured**. Additionally, no ground-truth reference transcripts exist for the cached `test_wavs/` files.
3. **OmniVoice & VoiceStudio Live Synthesis (`OQ-11`):**
   - VoiceStudio GUI/daemon was not running during the spike (`voicestudio status` → `running: false`).
   - Standalone `/Applications/VoiceStudio.app/Contents/Resources/bin/omnivoice-tts-darwin-arm64` and `tts-server-darwin-arm64` failed with `dyld: Library not loaded: @rpath/libggml.0.dylib` (referencing a build-machine `/var/folders/...` path).
   - Live TTS RTF, Time-to-First-Audio, and peak RAM remain **unmeasured** in LUNA (only historical `omnivoice.log` durations of 88.77–117.94 s were observed).
4. **Local Embedding Model (`OQ-15`):** Zero dedicated embedding models exist in Ollama or HF caches; semantic retrieval speed/quality remains **untested**.
5. **Wake-Word (`openWakeWord`), `Silero VAD`, `DeepFilterNet`:** Packages not installed; idle CPU % and barge-in latency remain **unmeasured**.

---

## 2. Measurement Caveats (Ollama Tests)

1. **Single-Prompt Sample Size:** Each Ollama model was tested on 1–2 representative prompts (JSON tool-call, Python coding, or synthetic PIL terminal PNG) rather than a 30-prompt evaluation suite. Multi-turn context drift and edge-case tool-calling accuracy remain to be tested.
2. **Context Window Fixed at `num_ctx = 4096`:** Larger context windows (`8192`+) will increase KV-cache unified memory usage—especially critical for `qwen3.5:9b`, which already reduced system free memory to **19%** at `4096`.
3. **Memory Metric Granularity:** `memory_pressure` reports whole-system free memory percentage (affected by normal macOS background activity), while `ollama ps` reports Ollama's allocated model size (`size` / `size_vram`).
4. **`qwen3-vl:4b` `think=false` Not Separately Timed:** `qwen3-vl:4b` was measured with default thinking (`13.765 s` TTFT); disabling thinking would likely reduce TTFT substantially, but that was not measured.

---

## 3. Open Questions That Must Remain OPEN

- **`OQ-10`:** Keep open for multi-prompt tool-calling accuracy & `qwen3-vl:4b` `think=false` verification (though initial latency/memory/quality baselines are now measured).
- **`OQ-11`:** Keep **OPEN** — live OmniVoice peak RAM & VoiceStudio API test not yet performed.
- **`OQ-12`:** Keep **OPEN** — STT WER, latency, and `.incomplete` HF blob checksum verification not yet performed.
- **`OQ-15`:** Keep **OPEN** — embedding model not yet selected or benchmarked.

---

## 4. Related Documentation

- [APPLE_M5_BENCHMARK_REPORT.md](./APPLE_M5_BENCHMARK_REPORT.md) — Full analysis of executed tests.
- [APPLE_M5_BENCHMARK_RESULTS.md](./APPLE_M5_BENCHMARK_RESULTS.md) — Measured numbers table.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Unresolved items preserved.
