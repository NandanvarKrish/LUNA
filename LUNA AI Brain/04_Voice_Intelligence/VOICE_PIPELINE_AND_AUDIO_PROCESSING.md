# VOICE PIPELINE AND AUDIO PROCESSING

> **Decision Status:** `PROPOSED` (Audio Pipeline Design) | `UNDECIDED` (Specific Libraries & Parameters)

---

## 1. Frame-Level Audio Processing Pipeline

To keep latency low and CPU usage minimal on battery power, audio flows through a deterministic state machine operating on small PCM frames (16 kHz, 16-bit mono, 20–32 ms chunks = 320–512 samples):

1. **Capture Ring Buffer (`sounddevice` / native audio):**
   - Continuously captures frames into a lock-free ring buffer (keeping e.g. the last 2 seconds pre-roll so wake-word or PTT onset never clips the first syllable).
2. **Optional Noise Suppression (`DeepFilterNet`):**
   - Runs either continuously (if CPU budget < 5%) or activates only after wake-word / PTT trigger to save battery during idle listening.
3. **Activation Gate (`openWakeWord` or PTT):**
   - **Push-to-Talk:** Hotkey press immediately opens speech capture window.
   - **Wake-Word:** `openWakeWord` scores rolling audio windows; score > threshold transitions state from `IDLE` → `LISTENING` and plays an audible earcon.
4. **Endpointing (`Silero VAD`):**
   - Detects speech start and trails silence (e.g., 500–800 ms configurable pause) to slice complete utterances cleanly; caps maximum utterance duration (e.g., 30–60 s) to prevent runaway buffers.
5. **Speech-to-Text Dispatch:**
   - Sends finalized utterance (plus optional streaming intermediate chunks for live UI captions) to the active STT backend (`Parakeet TDT` or `Faster-Whisper`).
6. **Sentence-Chunked TTS Streaming:**
   - As the LLM streams tokens, a sentence boundary buffer splits natural phrases (`.`, `?`, `!`, or clause breaks) and feeds them sequentially to the TTS worker while playback runs asynchronously.

---

## 2. Voice Pipeline State Machine

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Listening: Wake-word / PTT press
    Listening --> Transcribing: Silero VAD speech-end / PTT release
    Transcribing --> Thinking: Final transcript ready
    Thinking --> Speaking: First TTS audio chunk ready
    Speaking --> Listening: Barge-in detected (VAD/PTT)
    Speaking --> Idle: Playback finished (or Follow-Up Listening if enabled)
    Listening --> Idle: Silence timeout / Cancel
```

---

## 3. Echo Cancellation & Playback Gating

When LUNA speaks through laptop speakers (rather than headphones), the microphone hears LUNA's own voice:
- **Best Case:** Use OS/hardware AEC (macOS VoiceProcessingIO / WebRTC AEC3) so barge-in works cleanly even over speakers.
- **Fallback Case:** If AEC is unavailable or unreliable on a device, require **PTT or headphone mode** for voice barge-in while keeping wake-word suppressed during active TTS playback.

---

## 4. Latency Budget Breakdown (`PROPOSED` Targets)

| Stage | Target Budget | Notes |
|---|---|---|
| Wake-word / PTT → Capture Ready | < 50 ms | Pre-roll ring buffer prevents clipped first word |
| VAD End-of-Speech Hangover | 400–700 ms | User-tunable (snappy vs patient pause) |
| Local STT (`Parakeet TDT 0.6B INT8` / `Whisper Base`) | 100–400 ms | Depends on utterance length & benchmark |
| Warm LLM Time-to-First-Sentence | 400–1,200 ms | Longer if model cold-swap is required |
| TTS First-Chunk Synthesis | 150–800 ms | Heavily dependent on OmniVoice vs lightweight fallback |

---

## 5. Related Documentation

- [VOICE_ARCHITECTURE.md](./VOICE_ARCHITECTURE.md) — High-level Voice Engine architecture.
- [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](./LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) — Specific cached STT/TTS models.
- [VOICE_UX_BARGE_IN_AND_SETTINGS.md](./VOICE_UX_BARGE_IN_AND_SETTINGS.md) — User controls & continuous listening policies.
- [AI_VOICE_AND_ACTION_VERIFICATION.md](../15_Testing_and_Quality/AI_VOICE_AND_ACTION_VERIFICATION.md) — Audio latency & WER test plan.
