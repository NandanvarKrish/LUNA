# HARDWARE CONSTRAINTS AND SCALING

> **Decision Status:** `CONFIRMED` (Apple M5 16 GB Dev Baseline; Cloud GPU Never Mandatory) | `UNDECIDED` (Minimum Supported End-User Spec, `OQ-16`)

---

## 1. Development Environment vs End-User Target Matrix

The owner's **MacBook Air M5 (16 GB unified memory, 512 GB SSD, Apple Silicon, macOS 27.0.1)** is the **development and benchmarking baseline**, not automatically the minimum requirement for all future LUNA users.

| Hardware Tier | RAM / VRAM | Expected LUNA Profile (`PROPOSED`) | Graceful Degradation Rules |
|---|---|---|---|
| **Tier A: Constrained (e.g., 8 GB RAM Laptop)** | 8 GB | Small 3B–4B quantized LLM (`qwen3:4b` or equivalent), `Whisper Tiny` / `Faster-Whisper Base`, FTS5 lexical search, lightweight TTS, PTT-only | Block 7–9B models by default with clear explanation; strict 1-model residency; disable heavy background indexing |
| **Tier B: Baseline Dev Target (Apple M5 / 16 GB)** | **16 GB** | `qwen3.5:9b` (solo) or `qwen3:8b` / `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr`, `Parakeet TDT` / `Faster-Whisper`, careful `OmniVoice` scheduling | Enforce 1–2 model cap; sequential LLM↔VLM↔TTS swapping; auto-evict on `MemoryWarn` |
| **Tier C: High-Memory Workstation (32–64+ GB)** | 32+ GB | Concurrent residency of primary LLM + VLM + STT + OmniVoice without swap latency; larger context windows (16k–32k) | Optional performance profile keeping warm models resident longer |

---

## 2. Graceful Degradation Principles

1. **Startup Hardware Profiler:** On first launch (and when system profile changes), detect OS, CPU arch, GPU/Metal/CUDA availability, total RAM, and free disk space.
2. **Never Silently OOM:** If a user selects a model exceeding safe RAM headroom (e.g., 9B model + 7 GB TTS on an 8 GB or heavily loaded 16 GB machine), warn clearly and offer the safe preset.
3. **No Cloud Fallback Mandate:** Even on constrained hardware, LUNA degrades to *smaller local models* or *deterministic tools*, never forcing a cloud GPU subscription.

---

## 3. Related Documentation

- [RESOURCE_MANAGEMENT.md](./RESOURCE_MANAGEMENT.md) — Detailed 16 GB unified memory budget.
- [LOCAL_AI_MODELS.md](./LOCAL_AI_MODELS.md) — Current local models mapped to memory tiers.
- [PROJECT_CONTEXT.md](../PROJECT_CONTEXT.md) — Verified dev machine specifications.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-16` (minimum hardware target).
