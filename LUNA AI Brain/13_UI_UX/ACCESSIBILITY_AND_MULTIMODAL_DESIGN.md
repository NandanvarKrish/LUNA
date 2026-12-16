# ACCESSIBILITY AND MULTIMODAL DESIGN

> **Decision Status:** `CONFIRMED` (Voice + Text + Visual Availability) | `PROPOSED` (Accessibility & Privacy Signifiers)

---

## 1. Multimodal Parity Principle

Although LUNA is **voice-first**, **every core capability must be 100% usable via keyboard and visual UI alone**—for quiet offices, accessibility needs, microphone failures, or users who prefer typing. Conversely, primary workflows should also support natural spoken control.

---

## 2. Accessibility Standards (`PROPOSED`)

- **Full Keyboard Navigation:** Every modal, confirmation card, command palette result, and sidebar view reachable via `Tab`, arrow keys, `Enter`, and `Esc` with visible focus rings.
- **Screen Reader & Semantic ARIA:** Proper ARIA roles, `aria-live` regions for streaming LLM tokens and status updates, and labelled icon buttons inside the webview UI.
- **Motion & Contrast:** Honor OS `prefers-reduced-motion` (disabling Framer Motion orb/drawer animations when enabled) and `prefers-contrast` / dark-light themes with WCAG AA text contrast.
- **Live Voice Transcripts & Captions:** Spoken input and LUNA's spoken TTS output always appear as readable text in the conversation log.

---

## 3. Unmistakable Hardware & Privacy Indicators

Because LUNA can access microphone audio and on-demand screen captures:
- **Mic Active Indicator:** Dedicated persistent visual badge + subtle animation whenever `sounddevice` capture is open (`Wake-Word`, `Listening`, or `Continuous` mode).
- **Screen Capture Indicator:** Distinct visual border/toast whenever `Vision Engine` captures a frame.
- **Offline Lock Badge:** Clear header indicator when outbound network tools are disabled.

---

## 4. Related Documentation

- [DESKTOP_UX_AND_INTERACTION_MODES.md](./DESKTOP_UX_AND_INTERACTION_MODES.md) — Core desktop surfaces.
- [VOICE_UX_BARGE_IN_AND_SETTINGS.md](../04_Voice_Intelligence/VOICE_UX_BARGE_IN_AND_SETTINGS.md) — Voice vs PTT & audio settings.
- [FEATURE_SECURITY_AND_PRIVACY.md](../02_Feature_Documentation/FEATURE_SECURITY_AND_PRIVACY.md) — Privacy toggles surfaced in UI.
- [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](../11_Technology_Stack/FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) — UI stack considerations.
