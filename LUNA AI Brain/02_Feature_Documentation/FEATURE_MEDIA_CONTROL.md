# Feature: Media Control

## 1. Overview
**Media Control** gives users seamless voice and UI control over system audio and local/desktop media playback—including play/pause, next/previous track, volume adjustments, active media app detection, playback status queries, and audio output device switching.

## 2. Purpose
To let users control music, podcasts, videos, and audio routing hands-free via LUNA—especially while coding, writing, or multitasking—and to coordinate media ducking cleanly with LUNA's own voice pipeline.

## 3. Problem Statement
Reaching for media keys or switching windows to pause Spotify/Apple Music/YouTube during voice commands or focused work breaks flow, and voice assistants often talk over loud background audio without ducking or pausing it.

## 4. Goals
- Support instant, zero-LLM-latency deterministic media actions once intent is recognized.
- Query live OS Now-Playing state and active audio output devices accurately.
- Duck or pause background media automatically while LUNA is listening or speaking (configurable).

## 5. Detailed Functionality
- **Play, Pause, Next & Previous:** Control active media session via OS media-session APIs or app-specific bridges.
- **Volume Control & Mute:** Set exact volume percentage, relative step (`+10%`, `-15%`), mute/unmute, and temporary ducking during voice turns.
- **Media Application Detection & Playback Status:** Report what app is playing, track title/artist (when exposed by OS Now Playing / MPRIS), and `Playing`/`Paused` state.
- **Audio Output Management:** List available speakers/headphones/AirPods/Bluetooth devices and switch default output device where supported by OS APIs.
- **Media Application Integration:** Enhanced adapters for common apps (Spotify, Apple Music, VLC, browser media sessions) with fallback to global OS media keys.
- **Voice-Controlled Media Interaction:** Natural spoken commands without waiting for heavy multi-step reasoning.

## 6. User Experience
- Compact Now-Playing strip in LUNA's drawer/overlay with playback buttons, volume slider, and output selector.
- Subtle spoken or chime confirmation (avoiding verbose TTS narration when the user just asked *"Pause music"*).

## 7. Voice Interaction
- *"Pause music"*, *"Skip this track"*, *"Set volume to 35%"*, *"What song is playing?"*, *"Switch audio to AirPods"*.
- **Auto-Ducking:** When wake-word or PTT activates, LUNA optionally lowers media volume temporarily so STT accuracy improves.

## 8. Text and Visual Interaction
- Command palette shortcuts (`/play`, `/pause`, `/vol 40`) and visual output device picker.

## 9. Internal Working Mechanism
1. Fast intent router recognizes media command (deterministic pattern match or lightweight `qwen3:8b` / `qwen3.5:9b` tool call).
2. Dispatches to OS **Media Adapter**:
   - **macOS:** MediaRemote / AppleScript (`Music`, `Spotify`, `System Events` volume), `CoreAudio` / `SwitchAudioSource`-style CoreAudio property calls.
   - **Windows:** Windows Global System Media Transport Controls (SMTC) + Core Audio (`pycaw` / Win32).
   - **Linux:** `MPRIS2` over D-Bus + PipeWire/PulseAudio (`pactl`/`wpctl`).
3. Queries updated playback/volume state to verify action actually applied.

## 10. Architecture
Operates as an OS adapter under **Computer Control Engine** and **Voice Engine** (for ducking), gated by **Security and Permission Engine**. See [APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md](../06_Computer_Control/APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md).

## 11. Required Components
- Cross-Platform Media Session Adapter
- System Audio Volume & Device Router
- Voice Pipeline Auto-Ducking Hook
- Playback State Verifier

## 12. AI Models and Runtime
- Deterministic fast-path handles explicit phrases with **0 ms LLM latency** when unambiguous; otherwise uses active local general LLM (`qwen3:8b` / `qwen3.5:9b`).

## 13. Technologies and Libraries
- macOS: `AppleScript`/`JXA`, `CoreAudio`, `NowPlaying` (`MediaRemote` private framework caveats noted!).
- Windows: `winsdk` SMTC + `pycaw` / `windows-rs`.
- Linux: `dbus-next` / `zbus` (MPRIS2) + `wpctl`/`pulsectl`. (`UNDECIDED`)

## 14. Data Flow
`Voice/Text Command` → `Fast Intent / Tool Call` → `OS Media/Audio Adapter` → `State Readback Verification` → `Silent/Minimal Confirmation`.

## 15. Permissions
- Low-risk (`T0/T1`) local control; macOS `Automation` permission required if scripting specific apps like Spotify or Apple Music directly.

## 16. Security and Privacy
- Local-only state inspection; track metadata is not persisted to long-term memory unless user enables music history.

## 17. Dependencies
- Depends on: [Computer Control](./FEATURE_COMPUTER_CONTROL.md), [Voice Activation and Control](./FEATURE_VOICE_ACTIVATION_AND_CONTROL.md) (for ducking coordination).

## 18. Error Handling
- No active media session → inform user *"Nothing appears to be playing"* rather than claiming it paused.
- Bluetooth output switch fails (device asleep/out of range) → report failure and keep current output.

## 19. Performance Requirements
- Command-to-playback change latency: < 200 ms for deterministic commands.

## 20. Testing and Acceptance Criteria
- Cross-OS adapter unit tests + live macOS tests verifying volume readback matches target within ±2% and play/pause toggles state reliably.

## 21. Limitations
- **macOS MediaRemote Caveats:** Recent macOS versions restrict private `MediaRemote` metadata access for third-party unsigned/sandboxed apps; AppleScript works reliably for Apple Music/Spotify, while browser tabs rely on media keys or browser extensions.
- Changing audio output while Bluetooth mic is active may switch codec to low-bitrate HFP/SCO.

## 22. Future Scope
- Smart context rules (e.g., auto-pause media when joining a video call) (`FUTURE`).

## 23. Related Documentation
- [APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md](../06_Computer_Control/APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md)
- [FEATURE_VOICE_ACTIVATION_AND_CONTROL.md](./FEATURE_VOICE_ACTIVATION_AND_CONTROL.md)
- [FEATURE_COMPUTER_CONTROL.md](./FEATURE_COMPUTER_CONTROL.md)
- [PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md](../14_Integrations_and_Plugins/PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md)

## 24. Decision Status
- Media control capabilities & ducking behavior: `PROPOSED` (Tier 2 priority)
- macOS Now-Playing adapter implementation approach: `UNDECIDED`
