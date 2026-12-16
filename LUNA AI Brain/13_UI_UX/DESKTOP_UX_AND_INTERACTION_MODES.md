# DESKTOP UX AND INTERACTION MODES

> **Decision Status:** `CONFIRMED` (Desktop App, Voice-First + Text/Visual Parity) | `PROPOSED` (Multi-Surface Desktop UX) | `UNDECIDED` (Final Identity Impact, `OQ-01`)

---

## 1. Purpose

Defines how users experience LUNA across its primary desktop surfaces without cluttering their workspace—adapting cleanly whether the owner chooses **AI Assistant**, **AI Operating Layer** (`PROPOSED`), or future **AI-Native Computing Environment** (`OQ-01`).

---

## 2. Three Primary Desktop Surfaces (`PROPOSED`)

| Surface | Trigger / Presence | Primary Purpose | Ideal For |
|---|---|---|---|
| **1. Ambient Voice Pill & Menu Bar / Tray** | Persistent tiny indicator / floating status pill during active voice turns | Shows `Idle` / `Listening` / `Thinking` / `Speaking` / `Screen Capture`, live waveform, and 1-click Mute / Abort / Offline Lock | Hands-free voice interaction without stealing window focus |
| **2. Quick Command Palette / Spotlight Overlay** | Global hotkey (user-configurable) | Rapid text input, slash commands, quick-capture notes/reminders, instant file/app search, and compact action previews | Keyboard-driven power users |
| **3. Main Workspace Window** | Opened from tray or expanded from palette | Full conversation threads, Knowledge Base & Memory Inspector, Automation Builder, System Health / Model Manager, Security & Audit Log, Gaming/Media/Productivity tabs | Deep research, reviewing diffs, managing settings |

---

## 3. Identity Alignment (`OQ-01`)

- **If Identity = AI Assistant:** Surfaces 2 & 3 dominate; Surface 1 stays minimal.
- **If Identity = AI Operating Layer (`PROPOSED`):** Surfaces 1 & 2 act as an always-available cross-app overlay bridging files, screen, and automation, while Surface 3 serves as the control & audit hub.
- **If Identity = AI-Native Computing Environment (`FUTURE`):** Surface 3 expands into dynamic task-centered workspaces.

---

## 4. Related Documentation

- [PRODUCT_IDENTITY.md](../01_Product_Foundation/PRODUCT_IDENTITY.md) — How identity shapes UX scope.
- [TRANSPARENCY_CONFIRMATION_AND_FEEDBACK_UX.md](./TRANSPARENCY_CONFIRMATION_AND_FEEDBACK_UX.md) — Action previews, permission prompts, and honest failure states.
- [ACCESSIBILITY_AND_MULTIMODAL_DESIGN.md](./ACCESSIBILITY_AND_MULTIMODAL_DESIGN.md) — Keyboard parity, screen readers, and visual privacy indicators.
- [VOICE_UX_BARGE_IN_AND_SETTINGS.md](../04_Voice_Intelligence/VOICE_UX_BARGE_IN_AND_SETTINGS.md) — Voice turn UX and barge-in.
- [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](../11_Technology_Stack/FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) — Tauri 2 + React + Tailwind candidate stack.
