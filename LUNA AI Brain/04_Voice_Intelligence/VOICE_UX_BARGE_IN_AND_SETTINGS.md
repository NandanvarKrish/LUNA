# VOICE UX, BARGE-IN, AND SETTINGS

> **Decision Status:** `CONFIRMED` (Voice-First + Text/Visual Parity) | `UNDECIDED` (Default Activation Mode & Continuous Listening Policy, `OQ-13`)

---

## 1. Activation Modes (`UNDECIDED` Default)

| Mode | How It Works | Battery / CPU Impact | Privacy Profile | Best For |
|---|---|---|---|---|
| **Push-to-Talk (PTT)** | Hold or toggle global hotkey / UI button | ~0% idle CPU | Highest privacy (mic closed until pressed) | Offices, noisy rooms, laptop battery |
| **Wake-Word + PTT** (`PROPOSED` Default) | `openWakeWord` listens for *"Hey Luna"* / *"Luna"* + PTT always available | Low (~2–5% CPU) | Mic buffer stays local & overwritten every ~2s | Hands-free desk work |
| **Continuous Listening** (`UNDECIDED` / Opt-in Only) | Silero VAD stays hot across follow-up turns without repeating wake-word | Moderate–High | Requires unmistakable live mic badge + auto-timeout | Multi-turn hands-free sessions |

> **Recommendation (`PROPOSED`):** Ship **Wake-Word + PTT** (with easy one-click PTT-only privacy mode), and restrict **Continuous Listening** to an explicit opt-in **Follow-Up Conversation Window** (e.g., 10 seconds after LUNA finishes speaking) rather than unbounded always-on transcription.

---

## 2. Barge-In & Interruption Design

- **Voice Barge-In:** While TTS is playing, Silero VAD (guarded by AEC or headphone detection) monitors for user speech > 250 ms; upon trigger, LUNA halts audio output within < 200 ms, truncates the un-spoken text buffer, and captures the new command.
- **Physical Barge-In:** Pressing `Esc`, PTT hotkey, or clicking the Stop Speaking icon immediately cancels TTS regardless of speaker feedback conditions.

---

## 3. Voice Personalization & Settings

Configurable controls in LUNA Settings (`PROPOSED`):
- **Activation Mode:** `Wake-Word + PTT`, `PTT Only`, `Follow-Up Window (X sec)`, `Muted`.
- **Input / Output Device Selection:** Explicit mic & speaker selection + auto-fallback rules.
- **STT Model Preset:** `Fast (Parakeet/Base)` vs `High Accuracy (Whisper Large Turbo)` vs `Battery Saver (Whisper Tiny)`.
- **TTS Voice & Speed:** Voice selection (OmniVoice voice profile / reference), speed multiplier (`0.8x`–`1.5x`), and "Brief Spoken Mode" toggle.
- **Language Support:** Auto-detect vs pinned language (e.g., English, multilingual via Whisper/Parakeet).
- **Audio Hygiene:** Noise reduction toggle (`DeepFilterNet`), media auto-ducking percentage, confirmation earcon volume.

---

## 4. Related Documentation

- [FEATURE_VOICE_ACTIVATION_AND_CONTROL.md](../02_Feature_Documentation/FEATURE_VOICE_ACTIVATION_AND_CONTROL.md) — Feature specification.
- [VOICE_PIPELINE_AND_AUDIO_PROCESSING.md](./VOICE_PIPELINE_AND_AUDIO_PROCESSING.md) — Signal-level pipeline.
- [DESKTOP_UX_AND_INTERACTION_MODES.md](../13_UI_UX/DESKTOP_UX_AND_INTERACTION_MODES.md) — Visual mic indicators and floating voice pill.
- [ACCESSIBILITY_AND_MULTIMODAL_DESIGN.md](../13_UI_UX/ACCESSIBILITY_AND_MULTIMODAL_DESIGN.md) — Ensuring users can always switch smoothly between voice and text.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-13`.
