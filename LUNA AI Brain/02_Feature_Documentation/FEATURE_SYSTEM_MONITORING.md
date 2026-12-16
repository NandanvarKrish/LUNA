# Feature: System Monitoring and Management

## 1. Overview
**System Monitoring and Management** provides real-time visibility into host hardware health—CPU, unified memory/RAM, disk storage, battery/thermals, active processes, and running applications—serving both user-facing system insights and LUNA's own internal resource governor.

## 2. Purpose
To keep users informed about what is consuming resources on their machine (including LUNA's own local AI models) and to prevent LUNA from triggering out-of-memory thrashing, thermal throttling, or battery drain on laptops like the 16 GB Apple M5 MacBook Air.

## 3. Problem Statement
Running local LLMs, vision models, and TTS engines on a 16 GB laptop without continuous memory, thermal, and process awareness causes sudden system sluggishness, swap storms, and battery drain—and users often lack clear answers to *"Why is my laptop slow right now?"*

## 4. Goals
- Collect accurate CPU, RAM/swap, disk, battery, and process metrics with negligible overhead (<1% CPU).
- Power **Resource Management** decisions (e.g., deciding whether `OmniVoice` or `qwen3.5:9b` can load safely).
- Let users inspect top resource consumers and perform safe, confirmed process/system controls.

## 5. Detailed Functionality
- **CPU & GPU/Memory Pressure Monitoring:** Per-core/total CPU load, unified memory breakdown (active, wired, compressed, swap used), and macOS memory pressure state (`Normal` / `Warn` / `Critical`).
- **Storage Monitoring:** Available SSD capacity, Ollama/HF model cache sizes, LUNA SQLite DB & log footprint.
- **Battery & Thermal Monitoring:** Charge percentage, AC vs battery power state, charging status, thermal pressure level (when exposed by OS without root).
- **Process & Application Monitoring:** Top CPU/RAM processes, LUNA child processes (sidecar, runtime, Playwright, TTS), and open user applications.
- **Resource Usage & Performance Insights:** Natural-language diagnosis (*"Docker and Chrome are using 9.4 GB RAM; unloading qwen3.5:9b freed 7.6 GB"*).
- **System Controls (Confirmed):** Safe termination (`SIGTERM` before `SIGKILL` with confirmation) of stuck non-system apps, purging LUNA's idle model cache, toggling low-power mode inside LUNA.
- **Background Monitoring & Alerts:** Configurable lightweight polling emitting threshold events (e.g., RAM > 85%, SSD free < 15 GB, battery < 15%).

## 6. User Experience
- Compact **System Health Pill / Drawer** showing live RAM bar (highlighting LUNA AI allocation vs OS/Apps), active resident model(s), battery mode, and quick "Unload Idle Models" button.

## 7. Voice Interaction
- *"How much RAM is free right now?"*
- *"Which apps are using the most memory?"*
- *"Switch LUNA to battery-saver mode"*

## 8. Text and Visual Interaction
- Live telemetry dashboard cards, sparkline graphs, per-model RAM attribution table, and process termination confirmation dialogs.

## 9. Internal Working Mechanism
1. Lightweight sampler polls OS telemetry every 2–5 s while dashboard is open (or 10–30 s in background) via native OS APIs (`sysctl` / `vm_stat` / `psutil` / `sysinfo` crate).
2. Computes rolling averages and macOS memory-pressure tier.
3. Publishes internal `ResourcePressureEvent` signals to the **Model Runtime Layer** and **Automation Engine** so heavy background jobs pause when battery is low or RAM is tight.

## 10. Architecture
Implements the **System Monitoring Engine**, feeding **LUNA Core**, **Model Runtime Layer**, **Automation Engine**, and **Desktop Interface**. See [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) and [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md).

## 11. Required Components
- OS Telemetry Collector (CPU, RAM, Swap, Disk, Battery, Processes)
- LUNA Subsystem & Model Memory Attributor
- Threshold & Event Publisher
- Safe Process Control Adapter
- Historical Ring-Buffer (short-term metrics for charts)

## 12. AI Models and Runtime
- **Zero AI models required** for metric collection, threshold alerts, or UI rendering.
- Optional `qwen3:8b` / `qwen3.5:9b` summarizes system bottlenecks on user request using live structured metrics (never guessed numbers).

## 13. Technologies and Libraries
- Rust: `sysinfo` crate, macOS `IOKit` / `mach` APIs (`UNDECIDED`).
- Python: `psutil`, `subprocess` wrappers (`memory_pressure`, `pmset`, `df`) (`UNDECIDED`).

## 14. Data Flow
`OS Kernel Metrics` → `Telemetry Collector` → `(1) Resource Governor / Model Eviction` + `(2) UI Health Drawer` + `(3) Optional LLM Insight Tool`.

## 15. Permissions
- Standard unprivileged user process inspection works for user-owned processes; killing other users'/root processes or reading restricted hardware sensors is blocked/unsupported without explicit OS privilege (LUNA should not require permanent root).

## 16. Security and Privacy
- All telemetry remains strictly local.
- Killing processes requires explicit user confirmation and blocks critical OS processes (`kernel_task`, `launchd`, `WindowServer`, etc.).

## 17. Dependencies
- Depends on: OS telemetry APIs, [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md) (for process kill actions).
- Critical dependency for: [AI Assistant and Intelligence](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md), [Voice Activation and Control](./FEATURE_VOICE_ACTIVATION_AND_CONTROL.md), [Automation Engine](./FEATURE_AUTOMATION_ENGINE.md), [Gaming Hub](./FEATURE_GAMING_HUB.md).

## 18. Error Handling
- Sensor unavailable (e.g., desktop Mac with no battery, or Apple Silicon thermal API restricted without entitlements) → report `N/A` cleanly instead of crashing or inventing readings.

## 19. Performance Requirements
- Background polling overhead: < 0.5% CPU and < 15 MB RAM.

## 20. Testing and Acceptance Criteria
- Unit tests verifying metric parsing, `N/A` battery handling, and protected-process kill rejection.
- Load test verifying automatic model-eviction trigger fires when simulated RAM exceeds threshold.

## 21. Limitations
- Detailed per-GPU/ANE power draw or fan RPM on Apple Silicon may require privileged APIs (`powermetrics` needs `sudo`) that LUNA will not demand by default.

## 22. Future Scope
- Historical resource trend diagnostics and automated model-quantization recommendations based on observed hardware pressure (`FUTURE`).

## 23. Related Documentation
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md)
- [HARDWARE_CONSTRAINTS_AND_SCALING.md](../12_Local_Infrastructure/HARDWARE_CONSTRAINTS_AND_SCALING.md)
- [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md)
- [FEATURE_GAMING_HUB.md](./FEATURE_GAMING_HUB.md)

## 24. Decision Status
- Core RAM/model-guard telemetry: `PROPOSED` (critical to `CONFIRMED` 16 GB efficiency goal)
- Telemetry implementation language (Rust `sysinfo` vs Python `psutil`): `UNDECIDED`
