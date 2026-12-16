# APPLICATION AND MEDIA CONTROL INTERFACES

> **Decision Status:** `PROPOSED` (Interface Contracts) | `UNDECIDED` (Exact OS Bindings)

---

## 1. Purpose

Defines the clean, typed internal contracts exposed by the **Computer Control Engine** to **LUNA Core** for managing applications, windows, system settings, media playback, and gaming launch states.

---

## 2. Typed Interface Contracts (`PROPOSED`)

### 2.1 Application & Window Interface (`AppWindowPort`)
- `list_installed_apps() -> list[AppDescriptor]`
- `list_running_apps() -> list[RunningApp]`
- `launch_app(identifier, args?) -> ActionOutcome` *(verifies PID/bundle presence)*
- `focus_app(identifier) -> ActionOutcome` *(verifies frontmost app matches)*
- `list_windows(app_id?) -> list[WindowInfo]`
- `set_window_bounds(window_id, rect) -> ActionOutcome` *(verifies resulting frame)*
- `quit_app(identifier, force=False) -> ActionOutcome` *(`force=True` requires `T2/T3` confirmation)*

### 2.2 Accessibility & UI Interface (`AccessibilityPort`)
- `get_ui_tree(window_id, max_depth=4) -> UiNode` *(capped depth/node count so LLM context is not flooded)*
- `find_elements(window_id, role?, title_contains?) -> list[UiNode]`
- `invoke_element(element_ref, action="press"|"set_value", value?) -> ActionOutcome`

### 2.3 Media & Audio Interface (`MediaAudioPort`)
- `get_playback_status() -> MediaStatus` (`app`, `state`, `title?`, `artist?`)
- `control_playback(command: "play"|"pause"|"toggle"|"next"|"previous") -> ActionOutcome`
- `get_volume() -> VolumeState` / `set_volume(percent, mute?) -> ActionOutcome`
- `duck_volume(factor, restore_token)` / `restore_volume(restore_token)` *(used by Voice Engine)*
- `list_audio_outputs() -> list[AudioDevice]` / `set_audio_output(device_id) -> ActionOutcome`

### 2.4 System Settings Interface (`SettingsPort`)
- Strictly allowlisted safe settings only (e.g., `appearance: dark|light`, `dnd: on|off`, `brightness`, `wifi` where OS permits without admin locks). Arbitrary raw `defaults write` commands are **not** exposed as open-ended unconfirmed tools.

---

## 3. Integration with Gaming Hub & Media Ducking

- **Voice Auto-Ducking:** `VoicePipeline` calls `duck_volume()` on wake-word/PTT trigger and guarantees `restore_volume()` in a `finally` block even if transcription fails or barge-in cancels playback.
- **Gaming Launch:** `GamingHub` uses `AppWindowPort` + launcher URIs (`steam://...`) and queries `list_running_apps()` to verify launch success and exit recovery.

---

## 4. Related Documentation

- [COMPUTER_CONTROL_ARCHITECTURE.md](./COMPUTER_CONTROL_ARCHITECTURE.md) — Escalation ladder & verification rules.
- [OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](./OS_INTEGRATION_MACOS_WINDOWS_LINUX.md) — OS implementations behind these ports.
- [FEATURE_MEDIA_CONTROL.md](../02_Feature_Documentation/FEATURE_MEDIA_CONTROL.md) — Media Control feature spec.
- [FEATURE_GAMING_HUB.md](../02_Feature_Documentation/FEATURE_GAMING_HUB.md) — Gaming Hub feature spec.
- [SUBSYSTEM_RESPONSIBILITIES_AND_INTERFACES.md](../10_System_Architecture/SUBSYSTEM_RESPONSIBILITIES_AND_INTERFACES.md) — System-wide subsystem contracts.
