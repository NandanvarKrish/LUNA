# Feature: Gaming Hub

## 1. Overview
**Gaming Hub** is a proposed quality-of-life feature set for desktop gamers—offering local game library discovery across supported launchers, quick voice/UI game launching, pre-game system profiles, lightweight resource snapshots, and optional gaming workflow automations, without promising universal launcher integration or automatic game optimization.

## 2. Purpose
To give users who game on their desktop a convenient, low-overhead hub inside LUNA to find installed titles, switch into a distraction-free "gaming mode" (muting heavy background LUNA models!), and launch games effortlessly.

## 3. Problem Statement
Games are scattered across Steam, Epic Games, GOG, macOS `/Applications`, and standalone executables, while running heavy local AI models in the background during gameplay steals precious unified RAM and GPU cycles on a 16 GB machine.

## 4. Goals
- Discover locally installed games from well-documented launcher manifests where present.
- Automatically **unload LUNA's heavy resident AI models** when entering a gaming profile to maximize RAM/GPU headroom (`PROPOSED`).
- Offer clean launch controls, optional session automations (e.g., open Discord, adjust volume), and honest performance metrics.

## 5. Detailed Functionality
- **Gaming Library Discovery (`PROPOSED`):** Read local manifest files (e.g., Steam `libraryfolders.vdf` / `.acf`, macOS `/Applications`, user-added folders) to build a unified local game list.
- **Game Launching:** Launch discovered games via launcher URI (`steam://rungameid/...`) or direct app bundle, verifying process start.
- **Game-Related Integrations:** Optional hooks into voice/media (e.g., pause music, mute wake-word during competitive voice chat, launch companion apps).
- **Gaming System Profiles:** Toggle LUNA into **"Game Mode"**—evicting resident 4–8 GB LLMs/VLMs, throttling background automation/indexing, and optionally setting Do Not Disturb.
- **Performance Information & Resource Monitoring:** Surface CPU, unified RAM, and battery/power state via [System Monitoring](./FEATURE_SYSTEM_MONITORING.md) without claiming kernel-level FPS injection unless supported.
- **Possible Overlays (`FUTURE` / `UNDECIDED`):** Optional compact non-intrusive HUD or secondary-monitor widget; **never** injecting DLLs/hooks into anti-cheat-protected game processes.
- **Gaming Workflow Automation:** User-configured pre-launch and post-exit routines via [Automation Engine](./FEATURE_AUTOMATION_ENGINE.md).

## 6. User Experience
Clean card grid of discovered games with cover art (local/cached only unless online fetch opted in), `Play` button, `Game Mode` toggle badge, and per-game automation switches.

## 7. Voice Interaction
- *"Launch Hades"* (triggers Game Mode if enabled, launches game, confirms process started).
- *"Turn on Game Mode and unload AI models"*
- *"What's my current RAM usage?"*

## 8. Text and Visual Interaction
- Library filter/search, manual "Add Game Executable" fallback for unsupported launchers, and pre/post-launch checklist preview.

## 9. Internal Working Mechanism
1. Manifest scanner reads known local launcher config files (read-only) + user-registered paths.
2. When user launches a game with Game Mode enabled:
   - Signal **Model Runtime Layer** to unload heavy LLMs/VLMs, reclaiming ~3–8 GB unified memory.
   - Pause non-urgent background indexing/automations.
   - Execute launch URI/app via **Computer Control Engine** and verify process appearance.
3. On game process exit, restore user's preferred idle LUNA profile.

## 10. Architecture
Operates as an optional module under **Integrations** + **Desktop Interface**, leveraging **System Monitoring Engine**, **Automation Engine**, **Computer Control Engine**, and **Resource Management**. See [PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md](../14_Integrations_and_Plugins/PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md) and [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md).

## 11. Required Components
- Launcher Manifest Parsers (Steam VDF/ACF, manual registry)
- Game Mode Resource Profile Controller
- Process Launch & Exit Watcher
- Gaming Hub UI Grid

## 12. AI Models and Runtime
- **Zero AI models required** during gameplay; the primary AI optimization is *unloading* models cleanly before a game starts!
- Optional local LLM used only out-of-game to build pre-launch automations.

## 13. Technologies and Libraries
- `vdf` parser (Python/Rust), OS app/process launchers, `psutil` / `sysinfo` for process exit detection (`UNDECIDED`).

## 14. Data Flow
`Launcher Manifests` → `Library Index (SQLite)` → `User Launch Request` → `Game Mode (Unload Models)` → `OS Launch` → `Verify Process` → `Watch Exit → Restore Profile`.

## 15. Permissions
- Read-only access to launcher install folders; app launch permission; optional Do Not Disturb / notification toggle.

## 16. Security and Privacy
- **Zero Anti-Cheat Interference:** Strictly **never** inject overlays, memory readers, or hooks into protected game binaries (prevents anti-cheat bans).
- Local play-time/library metadata stays strictly on device.

## 17. Dependencies
- Depends on: [System Monitoring](./FEATURE_SYSTEM_MONITORING.md), [Computer Control](./FEATURE_COMPUTER_CONTROL.md), [Automation Engine](./FEATURE_AUTOMATION_ENGINE.md).

## 18. Error Handling
- Unsupported/missing launcher → allow manual executable addition; never claim universal auto-discovery.
- Game fails to start → report exit/timeout honestly and restore LUNA's normal resource profile.

## 19. Performance Requirements
- While a game is active, LUNA's idle footprint should drop to minimal host shell (< 150 MB RAM, < 1% CPU).

## 20. Testing and Acceptance Criteria
- Parser unit tests on Steam VDF/ACF fixtures.
- Integration test verifying Game Mode successfully evicts resident Ollama/voice models and reclaims RAM before launch.

## 21. Limitations
- **Proposed / Future Scope (`PROPOSED` / `FUTURE`):** Not all third-party launchers (Battle.net, Riot, Xbox App, EA, itch.io) expose clean local manifests or reliable launch URIs.
- **No Automatic Game Optimization:** LUNA does not claim magic FPS boosts, GPU overclocking, or per-game driver tuning; its genuine benefit is freeing unified RAM/CPU by stepping out of the way.
- **Fullscreen Overlay Constraints:** macOS/Windows fullscreen exclusive games and anti-cheat systems restrict external overlays.

## 22. Future Scope
- Controller/gamepad navigation for Gaming Hub UI; Discord/OBS scene-switch workflow presets (`FUTURE`).

## 23. Related Documentation
- [PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md](../14_Integrations_and_Plugins/PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md)
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md)
- [FEATURE_SYSTEM_MONITORING.md](./FEATURE_SYSTEM_MONITORING.md)
- [FEATURE_PRIORITIZATION.md](./FEATURE_PRIORITIZATION.md)

## 24. Decision Status
- All Gaming Hub capabilities: `PROPOSED` / `FUTURE` (Tier 3 priority; `DEC-020`)
- Supported launchers & overlay feasibility: `UNDECIDED`
