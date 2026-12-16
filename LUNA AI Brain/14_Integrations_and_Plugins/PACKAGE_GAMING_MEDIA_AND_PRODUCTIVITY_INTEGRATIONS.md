# PACKAGE, GAMING, MEDIA, AND PRODUCTIVITY INTEGRATIONS

> **Decision Status:** `PROPOSED` (Integration Adapters) | `FUTURE` (Gaming Overlays & External Calendar Sync)

---

## 1. Purpose

Documents the specialized integration adapters that connect LUNA Core to host package managers, local game launchers, desktop media players, and personal productivity stores—all obeying least-privilege permissions and honest capability limits.

---

## 2. Adapter Summary

| Domain | Feature Spec | Local Data / OS Hooks | Key Safety / Honesty Rule |
|---|---|---|---|
| **Package Management** | [FEATURE_PACKAGE_MANAGEMENT.md](../02_Feature_Documentation/FEATURE_PACKAGE_MANAGEMENT.md) | macOS `brew` (`--json=v2`), Windows `winget`, Linux `apt`/`flatpak`, `/Applications` scan | Always show exact `argv` command preview + dependency delta; `T3` confirmation required before install/upgrade/uninstall |
| **Gaming Hub** | [FEATURE_GAMING_HUB.md](../02_Feature_Documentation/FEATURE_GAMING_HUB.md) | Steam `libraryfolders.vdf` / `.acf`, `/Applications`, manual user paths, `Game Mode` model eviction | Never claim universal launcher discovery or FPS optimization; **never** inject hooks/overlays into anti-cheat processes |
| **Media Control** | [FEATURE_MEDIA_CONTROL.md](../02_Feature_Documentation/FEATURE_MEDIA_CONTROL.md) | macOS AppleScript (`Music`/`Spotify`) + CoreAudio; Windows SMTC; Linux MPRIS2 + `wpctl` | Query actual playback/volume state to verify; duck cleanly during voice turns |
| **Productivity** | [FEATURE_PRODUCTIVITY.md](../02_Feature_Documentation/FEATURE_PRODUCTIVITY.md) | Local SQLite (`tasks`, `reminders`, `notes`, FTS5); optional `.ics` / OS EventKit calendar bridge | 100% offline local store first; date/time ambiguity clarified before saving |

---

## 3. Shared Adapter Contract

Every integration adapter implements:
- `probe_availability() -> AdapterStatus` (reports cleanly if `brew` or `Steam` is not installed)
- `discover_capabilities() -> list[ToolSpec]`
- `execute(tool_call) -> VerifiedOutcome`

---

## 4. Related Documentation

- [FEATURE_PACKAGE_MANAGEMENT.md](../02_Feature_Documentation/FEATURE_PACKAGE_MANAGEMENT.md)
- [FEATURE_GAMING_HUB.md](../02_Feature_Documentation/FEATURE_GAMING_HUB.md)
- [FEATURE_MEDIA_CONTROL.md](../02_Feature_Documentation/FEATURE_MEDIA_CONTROL.md)
- [FEATURE_PRODUCTIVITY.md](../02_Feature_Documentation/FEATURE_PRODUCTIVITY.md)
- [APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md](../06_Computer_Control/APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md)
- [FEATURE_PRIORITIZATION.md](../02_Feature_Documentation/FEATURE_PRIORITIZATION.md)
