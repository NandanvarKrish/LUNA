# Feature: Voice Activation and Voice Control

## 1. Overview
**Voice Activation and Voice Control** provides LUNA's primary, hands-free interaction loop: wake-word or push-to-talk capture, acoustic noise suppression, Voice Activity Detection (VAD), local Speech-to-Text (STT), streaming local Text-to-Speech (TTS), and voice interruption (barge-in).

## 2. Purpose
To make interacting with a desktop computer as fast and natural as speaking to a capable assistant—without sending private microphone audio to cloud servers.

## 3. Problem Statement
Existing desktop voice assistants either require cloud servers (Apple Siri/cloud pipelines, Alexa), cannot execute real multi-step local tasks, suffer from awkward turn-taking without barge-in, or consume excessive background RAM/battery on laptops.

## 4. Goals
- Support reliable local-first voice input and spoken output offline.
- Provide instant **Push-to-Talk (PTT)** alongside optional **Wake-Word** activation and carefully gated **Continuous Listening** (if approved).
- Achieve responsive conversational latency while respecting the 16 GB unified memory budget.
- Give the user unmistakable visual/audio feedback whenever the microphone is active.

## 5. Detailed Functionality
- **Wake-Word Detection:** Low-CPU local keyword spotting (e.g., *"Hey Luna"*) using lightweight audio frames before activating STT.
- **Push-to-Talk (PTT) Fallback:** Global hotkey or UI mic button for noisy environments, shared rooms, or battery-saving mode.
- **Voice Activity Detection (VAD):** Neural start/end-of-speech segmentation so LUNA stops listening cleanly after natural pauses without clipping sentences.
- **Continuous Listening (`UNDECIDED` — Requires Approval):** Optional short follow-up listening window after a response (conversational mode) or always-on mode, strictly bounded by privacy indicators and timeout controls.
- **Background Noise Handling & Noise Reduction:** Optional real-time speech enhancement filter before VAD/STT to suppress fans, keyboard clicks, and ambient chatter.
- **Speech-to-Text (STT):** Local transcription of captured speech buffers, with streaming or chunked partial display in the UI.
- **Text-to-Speech (TTS) & Streaming Responses:** Sentence-chunked local synthesis so LUNA begins speaking the first sentence while the LLM generates the rest.
- **Voice Interruption & Barge-In:** Detecting user speech (or PTT press) during TTS playback, immediately halting audio output, flushing TTS queue, and capturing the interrupting command.
- **Microphone & Audio Device Management:** Selecting input/output devices, handling Bluetooth headset profile switches, mute state, and macOS TCC mic permissions.
- **Voice Personalization, Language Support & Settings:** Selecting voice profiles, speaking rate, activation mode, sensitivity thresholds, and STT/TTS model presets.

## 6. User Experience
- **Ambient Indicator:** A minimal floating pill or tray icon shows `Idle`, `Listening`, `Processing`, `Speaking`, or `Muted`.
- **Live Transcript:** Spoken words appear immediately in the UI so users verify LUNA heard them accurately before irreversible actions run.
- **Graceful Fallback:** If mic permission is denied or no mic is connected, LUNA immediately offers text input without failing.

## 7. Voice Interaction
This feature *is* LUNA's voice layer. It normalizes raw microphone PCM streams into clean text requests for [AI Assistant and Intelligence](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md) and speaks structured, TTS-safe responses back.

## 8. Text and Visual Interaction
- Visual settings panel for audio device selection, wake-word sensitivity, PTT keybind, TTS voice/speed, and privacy auto-mute rules.
- Real-time waveform / VAD activity meter and live editable transcript preview.

## 9. Internal Working Mechanism
1. `sounddevice` (or native OS audio stream) captures 16 kHz mono PCM frames in small ring buffers (e.g., 20–32 ms frames).
2. Optional **DeepFilterNet** (or lightweight DSP) denoises incoming frames.
3. **Silero VAD** detects speech onset/offset; **openWakeWord** (if wake-word mode active) listens continuously on minimal CPU (<2–5%) until triggered.
4. Once speech completes, audio segment is dispatched to local STT (**Parakeet TDT 0.6B v3 INT8** or **Faster-Whisper**).
5. Transcript is sent to AI Intelligence; streamed response sentences enter TTS queue (**OmniVoice** / VoiceStudio or lightweight fallback).
6. During TTS playback, VAD/AEC monitors for user speech to trigger **barge-in**.

## 10. Architecture
Realizes the **Voice Engine** subsystem, interfacing with **Desktop Interface**, **LUNA Core**, **AI Intelligence Engine**, **Model Runtime Layer**, and **Security and Permission Engine**. See [VOICE_ARCHITECTURE.md](../04_Voice_Intelligence/VOICE_ARCHITECTURE.md) and [VOICE_PIPELINE_AND_AUDIO_PROCESSING.md](../04_Voice_Intelligence/VOICE_PIPELINE_AND_AUDIO_PROCESSING.md).

## 11. Required Components
- Audio Capture & Playback Manager (with echo/barge-in control)
- Noise Suppression Filter
- Wake-Word Listener + Global Hotkey (PTT) Listener
- Neural VAD Segmenter
- Local STT Adapter
- Chunked Local TTS Synthesizer & Playback Queue

## 12. AI Models and Runtime
Existing local Hugging Face cache assets (`VERIFIED` on disk; runtime integration `UNVERIFIED`):
- **STT Candidates:**
  - `csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8` (660 MB) — fast INT8 ONNX (`PROPOSED` primary candidate).
  - `deepdml/faster-whisper-large-v3-turbo-ct2` (1.5 GB) — high-accuracy multilingual candidate.
  - `Systran/faster-whisper-base` (141 MB) & `csukuangfj/sherpa-onnx-whisper-tiny` (285 MB) — low-RAM fallback candidates.
- **TTS Candidates:**
  - `k2-fsa/OmniVoice` (3.1 GB cache, 2.3 GB `model.safetensors`), tested locally via **VoiceStudio** (~7 GB RAM during generation, releases when idle). API exposure of VoiceStudio is **unverified**.
  - Lightweight fallback TTS (`UNDECIDED`) recommended if 7 GB peak TTS collides with a 7.6 GB LLM on 16 GB RAM.
- **Wake-word / VAD / Denoise Candidates:** `openWakeWord`, `Silero VAD`, `DeepFilterNet`.

## 13. Technologies and Libraries
- `sounddevice` (PortAudio), `sherpa-onnx` / `onnxruntime`, `faster-whisper` (CTranslate2), `silero-vad`, `openWakeWord`, `DeepFilterNet`, native macOS CoreAudio / AVAudioEngine (`UNDECIDED`).

## 14. Data Flow
`Mic Audio (16kHz PCM)` → `Denoise` → `Wake-Word / PTT Gate` → `Silero VAD` → `Local STT` → `Transcript Text` → `AI Intelligence` → `Response Text Chunks` → `Local TTS` → `Speaker Audio Output`.

## 15. Permissions
- macOS TCC **Microphone** permission (`NSMicrophoneUsageDescription`).
- **Accessibility / Input Monitoring** permission if global Push-to-Talk hotkeys are captured system-wide on macOS.

## 16. Security and Privacy
- Raw audio buffers remain strictly in volatile RAM and are discarded immediately after transcription (no default disk recording).
- Hardware/UI indicator visibly displays when mic stream is open.
- Acoustic Echo Cancellation (AEC) or playback gating prevents LUNA's own TTS from triggering itself.

## 17. Dependencies
- Depends on: OS Audio subsystem, Model Runtime / Voice Engine, [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md), [System Monitoring](./FEATURE_SYSTEM_MONITORING.md) (RAM guard before launching 7 GB OmniVoice).
- Feeds: [AI Assistant and Intelligence](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md), [Media Control](./FEATURE_MEDIA_CONTROL.md) (ducking media volume while listening/speaking).

## 18. Error Handling
- Mic unplugged / Bluetooth HFP switch failure → fall back to default OS input or text mode with notification.
- Incomplete HF cache checksums (`.incomplete` blobs observed in cache) → validate snapshot integrity before loading; fall back to verified model.
- TTS memory pressure → pause heavy LLM or use compact TTS fallback instead of crashing.

## 19. Performance Requirements
- Wake-word idle CPU target: < 3–5% on Apple M5 (`PROPOSED`).
- End-to-end voice turn latency (end-of-speech → first spoken audio): target < 1.5–2.5 s with Parakeet/Whisper-Base + fast TTS (`PROPOSED`, subject to OmniVoice benchmark).

## 20. Testing and Acceptance Criteria
- Word Error Rate (WER) & latency benchmarks across clean, noisy, and accented speech samples.
- Barge-in stop latency test (< 200 ms playback halt).
- Memory leak & 8-hour idle wake-word battery/CPU test.

## 21. Limitations
- OmniVoice's reported ~7 GB generation RAM makes concurrent execution with `qwen3.5:9b` (7.6 GB) infeasible on 16 GB unified memory without model swapping or a lighter TTS path.
- VoiceStudio may not expose a headless local API.
- Background music or speakers without AEC can cause false wake-word triggers.

## 22. Future Scope
- Speaker verification (only respond to enrolled owner's voice).
- Emotion/prosody-aware conversational TTS (`FUTURE`).

## 23. Related Documentation
- [VOICE_ARCHITECTURE.md](../04_Voice_Intelligence/VOICE_ARCHITECTURE.md)
- [VOICE_PIPELINE_AND_AUDIO_PROCESSING.md](../04_Voice_Intelligence/VOICE_PIPELINE_AND_AUDIO_PROCESSING.md)
- [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md)
- [VOICE_UX_BARGE_IN_AND_SETTINGS.md](../04_Voice_Intelligence/VOICE_UX_BARGE_IN_AND_SETTINGS.md)
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md)

## 24. Decision Status
- Voice-first interaction with local models: `CONFIRMED`
- Wake-word vs continuous listening default (`OQ-13`), VoiceStudio/OmniVoice integration (`OQ-11`), and default STT selection (`OQ-12`): `UNDECIDED`
