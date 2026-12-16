# VOICE ARCHITECTURE

> **Decision Status:** `CONFIRMED` (Voice-First Direction, Local Processing) | `UNDECIDED` (Exact Activation Mode, STT Default, OmniVoice/VoiceStudio Integration)

---

## 1. Subsystem Overview

The **Voice Engine** turns spoken human speech into verified desktop intelligence and returns natural spoken audio—running completely offline on local hardware. It must balance **conversational responsiveness**, **acoustic reliability**, **strict privacy transparency**, and **16 GB unified memory constraints**.

---

## 2. Candidate End-to-End Voice Architecture

```mermaid
flowchart LR
    MIC["Microphone\n(sounddevice / CoreAudio 16kHz)"] --> DEN["Noise Reduction\n(DeepFilterNet - optional)"]
    DEN --> GATE{"Activation Gate\n(openWakeWord or PTT)"}
    GATE -->|Triggered| VAD["Speech Segmentation\n(Silero VAD)"]
    VAD --> STT["Local STT\n(Parakeet TDT / Faster-Whisper)"]
    STT --> CORE["LUNA Core & AI Intelligence\n(Local LLM Streaming)"]
    CORE -->|Sentence Chunks| TTS["Local TTS\n(OmniVoice / VoiceStudio or Fallback)"]
    TTS --> SPK["Speaker Output\n(+ Media Auto-Ducking)"]
    SPK -.->|Barge-In / AEC Monitor| VAD
```

---

## 3. Candidate Technology Stack (`UNDECIDED`)

| Stage | Candidates Previously Discussed | Status | Key Considerations |
|---|---|---|---|
| **Audio I/O** | `sounddevice` (PortAudio), CoreAudio/AVAudioEngine | `UNDECIDED` | Bluetooth HFP switching, sample-rate conversion, low-jitter ring buffers |
| **Noise Reduction** | `DeepFilterNet` | `UNDECIDED` | Improves STT in noisy rooms; measure CPU cost on M5 |
| **Wake Word** | `openWakeWord` | `UNDECIDED` | Custom *"Luna"* / *"Hey Luna"* training vs false-trigger tuning |
| **VAD** | `Silero VAD` | `UNDECIDED` | Lightweight neural speech endpointing & barge-in trigger |
| **STT** | `Parakeet TDT 0.6B v3 INT8`, `Faster-Whisper Large V3 Turbo`, `Faster-Whisper Base`, `Whisper Tiny ONNX` | `UNDECIDED` | All 4 exist in local HF cache (`VERIFIED` on disk); need WER + latency benchmark |
| **TTS** | `OmniVoice` (via `VoiceStudio` or direct), lightweight local fallback | `UNDECIDED` | `OmniVoice` observed in HF cache; VoiceStudio uses ~7 GB RAM during generation |

---

## 4. Key Architectural Challenges & Mitigations

1. **16 GB RAM Contention (`OmniVoice` ~7 GB + `qwen3.5:9b` 7.6 GB):**
   - Cannot safely peak both simultaneously on 16 GB unified memory alongside macOS (~3–4 GB).
   - Mitigations (`PROPOSED`): sequential LLM → unload/park → OmniVoice TTS, direct quantized/smaller TTS evaluation, or lightweight fast TTS for short confirmations while reserving OmniVoice for rich long-form speech (`OQ-11`).
2. **VoiceStudio API Uncertainty:**
   - VoiceStudio was tested manually by the owner; whether it exposes a programmatic local API is **unknown / unverified**. LUNA should inspect `k2-fsa/OmniVoice` direct inference vs VoiceStudio IPC before committing.
3. **Echo & Self-Triggering:**
   - Without Acoustic Echo Cancellation (AEC) or playback-state ducking/gating, LUNA's TTS output can feed back into the mic during barge-in monitoring.

---

## 5. Related Documentation

- [FEATURE_VOICE_ACTIVATION_AND_CONTROL.md](../02_Feature_Documentation/FEATURE_VOICE_ACTIVATION_AND_CONTROL.md) — Full 24-section feature spec.
- [VOICE_PIPELINE_AND_AUDIO_PROCESSING.md](./VOICE_PIPELINE_AND_AUDIO_PROCESSING.md) — Frame-level DSP, VAD, wake-word, and streaming mechanics.
- [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](./LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) — Detailed audit of HF cache assets and VoiceStudio constraints.
- [VOICE_UX_BARGE_IN_AND_SETTINGS.md](./VOICE_UX_BARGE_IN_AND_SETTINGS.md) — Activation policies, barge-in UX, and settings.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — Memory orchestration between Voice and LLM models.
