# RESOURCE MANAGEMENT

> **Decision Status:** `CONFIRMED` (16 GB Unified Memory Constraint, Efficiency Mandate) | `PROPOSED` (Memory Budgets, 1–2 Model Cap, Thermal/Battery Policies)

---

## 1. The 16 GB Unified Memory Reality

On the owner's **Apple M5 MacBook Air (16 GB unified memory / 512 GB SSD)**, CPU, GPU (Metal), Neural Engine, macOS, user apps (browser/IDE), and LUNA's AI models all share the **exact same 16 GB physical pool**:

| Memory Consumer | Realistic Footprint | Notes |
|---|---|---|
| **macOS 27 + WindowServer + Core Services** | ~3.5 – 4.5 GB | Baseline OS reservation |
| **User Foreground Apps (Browser / IDE / Music)** | ~2.5 – 5.0 GB | Active desktop workload |
| **LUNA Desktop Shell + Core + SQLite + VAD/Wake** | ~0.3 – 0.6 GB | Target lean footprint |
| **Available Headroom for AI + Voice Models** | **~6.5 – 9.5 GB** | Exceeding this causes macOS compression & SSD swap! |

### Why Concurrent Heavy Models Fail on 16 GB
- `qwen3.5:9b` (**7.6 GB**) + `OmniVoice` peak (**~7.0 GB**) = **14.6 GB** AI alone → **~19–22 GB total demand** → severe swap thrashing!
- Even `qwen3.5:9b` (7.6 GB) + `qwen3-vl:4b` (3.3 GB) = **10.9 GB** → leaves almost zero headroom when a browser/IDE is open.

---

## 2. Resource Governance Rules (`PROPOSED`)

1. **Strict 1–2 Model Residency Cap:**
   - **Heavy LLM (`qwen3.5:9b`, 7.6 GB):** Runs **alone** (no concurrent VLM or heavy TTS).
   - **Medium LLM (`qwen3:8b` 5.2 GB or `qwen2.5-coder:7b` 4.7 GB):** May briefly share residency only with lightweight STT (`Parakeet` ~0.7 GB or `Whisper Base` ~0.2 GB) or `glm-ocr` (2.7 GB) when macOS memory pressure is `Normal`.
2. **Sequential Swap Protocol for Vision & Voice:**
   - Screen-assist flow: Capture → load `glm-ocr`/`qwen3-vl` → extract text/VQA → unload VLM if `qwen3.5:9b` is needed next.
   - Voice flow with heavy TTS: If `OmniVoice` requires ~7 GB peak, unload/park the heavy LLM *after* generating text before synthesizing audio, or route short replies through a lightweight TTS (< 300 MB) (`OQ-11`).
3. **Idle TTL Eviction:** Unload dormant LLMs after 3–5 minutes idle (configurable) so LUNA returns RAM to the user's machine.
4. **Memory Pressure Emergency Eviction:** Hook `System Monitoring Engine` to macOS `memory_pressure`; on `Warn`/`Critical`, immediately evict all non-essential models and pause background RAG indexing/automations.

---

## 3. CPU, Thermal, Battery & SSD Management

- **Thermal Awareness (Fanless MacBook Air M5):** Sustained continuous inference on a fanless M5 chassis causes thermal throttling. LUNA throttles background tasks (document chunking, summarization queues) and avoids continuous polling loops when idle.
- **Battery Mode Policy:** When unplugged below e.g. 25% battery (configurable), offer/auto-switch to lighter models (`qwen3:8b` / `Whisper Base` / PTT-only instead of continuous wake-word + `DeepFilterNet`).
- **Disk Hygiene (512 GB SSD / 236 Gi Free):** Never duplicate model files across Ollama and HF caches; clean verified stale `.incomplete` temp blobs safely only with user consent; rotate local logs (max e.g. 100 MB).

---

## 4. Related Documentation

- [HARDWARE_CONSTRAINTS_AND_SCALING.md](./HARDWARE_CONSTRAINTS_AND_SCALING.md) — Target specs & degradation on 8 GB vs 32+ GB machines.
- [LOCAL_AI_MODELS.md](./LOCAL_AI_MODELS.md) — Exact GB sizes of all local models.
- [MODEL_ROUTING_AND_ORCHESTRATION.md](../03_AI_Intelligence/MODEL_ROUTING_AND_ORCHESTRATION.md) — Routing logic enforcing the 1–2 model cap.
- [FEATURE_SYSTEM_MONITORING.md](../02_Feature_Documentation/FEATURE_SYSTEM_MONITORING.md) — Live memory/battery telemetry feeding this governor.
- [FEATURE_GAMING_HUB.md](../02_Feature_Documentation/FEATURE_GAMING_HUB.md) — Game Mode model eviction profile.
