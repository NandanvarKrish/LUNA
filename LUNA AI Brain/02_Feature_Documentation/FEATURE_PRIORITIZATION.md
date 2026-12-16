# FEATURE PRIORITIZATION

> **Decision Status:** `PROPOSED` (Prioritization Framework — Final MVP Cutline `UNDECIDED`, see `OQ-03`)

---

## 1. Purpose

While LUNA's long-term scope spans 15 rich feature domains, attempting to build all 15 simultaneously risks schedule bloat, unstable OS integrations, and 16 GB memory contention. This document proposes a **four-tier prioritization framework** without removing any feature from LUNA's long-term roadmap.

---

## 2. Proposed Prioritization Tiers (`PROPOSED`)

### Tier 0 — Non-Negotiable Foundations (Must Exist Before Any Agent Action)
1. **Security & Privacy ([FEATURE_SECURITY_AND_PRIVACY.md](./FEATURE_SECURITY_AND_PRIVACY.md)):** Permission gates, confirmation prompts, path restrictions, audit logging.
2. **AI Assistant & Intelligence ([FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md)):** Local LLM runtime abstraction, tool-calling loop, outcome verification, truthful error reporting.
3. **System & Resource Telemetry ([FEATURE_SYSTEM_MONITORING.md](./FEATURE_SYSTEM_MONITORING.md) — Core RAM/Model Guard):** Real-time memory pressure awareness for 16 GB unified memory safety.

### Tier 1 — MVP Core Differentiators (`PROPOSED` Phase 1 Release)
4. **Voice Activation & Control ([FEATURE_VOICE_ACTIVATION_AND_CONTROL.md](./FEATURE_VOICE_ACTIVATION_AND_CONTROL.md)):** Push-to-talk + VAD + local STT/TTS (wake-word & barge-in progressively hardened).
5. **File Utilities ([FEATURE_FILE_UTILITIES.md](./FEATURE_FILE_UTILITIES.md)):** Safe file search, read, organize, PDF extraction, trash-first delete.
6. **Memory & Knowledge ([FEATURE_MEMORY_AND_KNOWLEDGE.md](./FEATURE_MEMORY_AND_KNOWLEDGE.md)):** SQLite conversation persistence, short/long-term user context, FTS5 + semantic document search.
7. **Computer Control — Safe Core ([FEATURE_COMPUTER_CONTROL.md](./FEATURE_COMPUTER_CONTROL.md)):** App launching/switching, window focus, accessibility-first actions, verified OS commands.

### Tier 2 — High-Leverage Multimodal & Daily Utility (`PROPOSED` v1.1 / v1.2)
8. **Screen Tools & Visual Intelligence ([FEATURE_SCREEN_TOOLS_AND_VISION.md](./FEATURE_SCREEN_TOOLS_AND_VISION.md)):** Capture, `glm-ocr:latest` OCR, `qwen3-vl:4b` VQA, privacy blacklists.
9. **Automation Engine ([FEATURE_AUTOMATION_ENGINE.md](./FEATURE_AUTOMATION_ENGINE.md)):** Natural-language multi-step workflows, schedules, event triggers, approval queues.
10. **Media Control ([FEATURE_MEDIA_CONTROL.md](./FEATURE_MEDIA_CONTROL.md)):** Play/pause, volume, track info, audio output switching.
11. **Productivity ([FEATURE_PRODUCTIVITY.md](./FEATURE_PRODUCTIVITY.md)):** Local tasks, reminders, notes, daily planning.
12. **Internet Tools ([FEATURE_INTERNET_TOOLS.md](./FEATURE_INTERNET_TOOLS.md)):** Optional web search, page fetch/summarization, gated download helper.

### Tier 3 — Specialized & Ecosystem Expansion (`PROPOSED` / `FUTURE`)
13. **Package Management ([FEATURE_PACKAGE_MANAGEMENT.md](./FEATURE_PACKAGE_MANAGEMENT.md)):** Homebrew/`winget`/`apt` discovery and previewed updates.
14. **Plugin & Extension System ([FEATURE_PLUGIN_AND_EXTENSION_SYSTEM.md](./FEATURE_PLUGIN_AND_EXTENSION_SYSTEM.md)):** Sandboxed third-party tools and manifests.
15. **Gaming Hub ([FEATURE_GAMING_HUB.md](./FEATURE_GAMING_HUB.md)):** Library discovery, game profiles, optional overlays.

---

## 3. Prioritization Scoring Matrix (Illustrative `PROPOSED`)

| Feature | User Value | Local-First Differentiator | Technical Risk | 16 GB RAM Impact | Proposed Tier |
|---|---|---|---|---|---|
| Security & Privacy | Critical | Critical | Medium | Negligible | Tier 0 |
| AI Intelligence | Critical | Critical | Medium | High (5–8 GB) | Tier 0 |
| Voice Control | High | High | High (VoiceStudio/latency) | Medium–High | Tier 1 |
| File Utilities | High | High | Low | Low | Tier 1 |
| Memory & Knowledge | High | High | Medium | Low–Medium | Tier 1 |
| Computer Control | High | High | High (OS/TCC quirks) | Low | Tier 1 (scoped) |
| Screen & Vision | High | High | Medium | Medium (3.3 GB VL) | Tier 2 |
| Automation Engine | High | High | Medium | Low | Tier 2 |
| Media Control | Medium | Medium | Low | Negligible | Tier 2 |
| Productivity | Medium | Medium | Low | Negligible | Tier 2 |
| Internet Tools | Medium | Low (optional) | Medium (prompt injection) | Low | Tier 2 |
| System Monitoring (full UI) | Medium | Medium | Low | Negligible | Tier 0 (guard) / Tier 2 (UI) |
| Package Management | Medium | Low | Medium (sudo/deps) | Negligible | Tier 3 |
| Plugin System | High (long-term) | High | High (sandboxing) | Variable | Tier 3 |
| Gaming Hub | Niche | Low | High (launchers/anti-cheat) | Must minimize during games | Tier 3 (`FUTURE`) |

---

## 4. Related Documentation

- [COMPLETE_FEATURE_CATALOG.md](./COMPLETE_FEATURE_CATALOG.md) — Summary table of all 15 features.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-03` awaiting owner sign-off on MVP cutline.
- [DEVELOPMENT_ROADMAP.md](../16_Development_Roadmap/DEVELOPMENT_ROADMAP.md) — 28-phase planning sequence.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — Why memory-heavy features cannot all stay active simultaneously.
