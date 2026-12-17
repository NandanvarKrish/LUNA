# Feature: Computer Control

## 1. Overview
**Computer Control** enables LUNA to safely inspect and interact with the operating system and desktop applications—launching and switching apps, managing windows, toggling supported system settings, typing, clicking, and executing verified UI or native OS actions.

## 2. Purpose
To bridge the gap between understanding a user's desktop goal and actually carrying out the clicks, keystrokes, window arrangements, and app controls on their machine.

## 3. Problem Statement
Users perform thousands of repetitive desktop actions (arranging windows, launching app sets, changing system settings, filling native dialogs) that require manual mouse/keyboard effort, yet raw blind GUI macros break whenever a window moves or DPI changes.

## 4. Goals
- Prefer deterministic, structured OS interfaces (native scripting, Accessibility trees, CLI tools) over brittle coordinate clicking.
- Support cross-platform abstractions while respecting macOS (`AppleScript/JXA`, `AXUIElement`), Windows (`PowerShell`, `UIA`), and Linux (`D-Bus`, `AT-SPI`) differences.
- Verify every executed action via OS state inspection before reporting success.
- Enforce strict permission boundaries and explicit limitations—**never claiming universal control over every application**.

## 5. Detailed Functionality
- **Application Launching & Switching:** Open apps by name/bundle ID, focus running apps, quit or restart unresponsive apps (with confirmation for force-quit).
- **Window Management:** Move, resize, tile/snap, minimize, maximize, or query active window title/bounds across displays.
- **System Settings Interaction:** Adjust supported settings (dark mode, Wi-Fi/Bluetooth toggle where permitted, Do Not Disturb, brightness/volume) via documented OS APIs.
- **Accessibility-Based Interaction:** Inspect UI hierarchy (buttons, menus, text fields, labels) and trigger semantic `AXPress` / `AXSetValue` actions without moving the mouse cursor.
- **Native OS Automation:** Execute vetted AppleScript/JXA (macOS), PowerShell/COM (Windows), or D-Bus/xdg (Linux) commands for supported apps.
- **Keyboard & Mouse/Pointer Control (Fallback):** Controlled keystrokes, shortcuts, scrolling, and pointer clicks when accessibility trees are unavailable.
- **Desktop Navigation:** Switch spaces/virtual desktops, reveal files in Finder/Explorer, trigger system dialogs safely.
- **Action Verification:** Re-query focused app, window title, element value, or screenshot diff after acting to confirm success.

## 6. User Experience
LUNA previews planned desktop actions—especially multi-step UI sequences or settings changes—and executes them visibly. Users can abort any active GUI sequence instantly via an emergency stop hotkey (e.g., `Esc` or mouse corner fail-safe).

## 7. Voice Interaction
Hands-free commands such as *"Open VS Code and snap it to the left half of the screen"*, *"Switch to Terminal"*, or *"Turn on Dark Mode"* map directly to typed Computer Control tools.

## 8. Text and Visual Interaction
- Shows target app name, accessibility element label, or screen region highlight before clicking.
- Action log in UI shows `Attempted` → `Verified` or `Failed / Unverified`.

## 9. Internal Working Mechanism
LUNA uses a **tiered control escalation ladder** (`PROPOSED`):
1. **Tier 1 — Native OS / App API or CLI:** Fastest, deterministic (e.g., `open -a`, `osascript` / AppleEvents, `wpctl`, `defaults`, D-Bus).
2. **Tier 2 — Semantic Accessibility Tree:** Query `AXUIElement` / UIA / AT-SPI to locate exact control by role + title + hierarchy and invoke semantic action.
3. **Tier 3 — Visual Grounding + Pointer/Keyboard Fallback:** Capture region via [Screen Tools and Visual Intelligence](./FEATURE_SCREEN_TOOLS_AND_VISION.md), locate target with `qwen3-vl:4b` / OCR, convert display coordinates (accounting for macOS Retina scale factor), and dispatch synthetic input (`CGEvent` / `PyAutoGUI`).
4. **Tier 4 — Post-Action Verification:** Re-check OS state (frontmost app, element value/state, window bounds, or mini-screenshot). If unchanged or unverifiable, report honestly.

## 10. Architecture
Implements the **Computer Control Engine** backed by OS-specific drivers, interacting with **LUNA Core**, **Vision Engine**, and **Security and Permission Engine**. See [COMPUTER_CONTROL_ARCHITECTURE.md](../06_Computer_Control/COMPUTER_CONTROL_ARCHITECTURE.md) and [OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](../06_Computer_Control/OS_INTEGRATION_MACOS_WINDOWS_LINUX.md).

## 11. Required Components
- OS Capability & Adapter Registry (macOS / Windows / Linux)
- App Discovery & Window Manager
- Accessibility Tree Inspector & Action Dispatcher
- Synthetic Input Driver (Keyboard/Mouse with fail-safe abort)
- Post-Action State Verifier

## 12. AI Models and Runtime
- No AI model required for deterministic Tier 1/2 commands once intent is parsed.
- `qwen3.5:9b` / `qwen3:8b` for mapping fuzzy user intent to structured actions.
- `qwen3-vl:4b` (3.3 GB) / `glm-ocr:latest` (2.7 GB) when Tier 3 visual UI grounding is required.

## 13. Technologies and Libraries
- **macOS (`UNDECIDED`):** `pyobjc-framework-ApplicationServices` (`AXUIElement`), `AppKit`/`Quartz` (`CGEvent`), `osascript` (AppleScript/JXA), or native Rust `core-foundation`/`accessibility-sys`.
- **Windows (`UNDECIDED`):** `uiautomation`, PowerShell, Win32 APIs.
- **Linux (`UNDECIDED`):** `pyatspi` / AT-SPI2, `dbus-next`, `xdotool`/`ydotool` (X11 vs Wayland constraints).
- **Cross-platform fallback:** `PyAutoGUI` (with explicit Retina/Wayland caveats).

## 14. Data Flow
`Intent + Target` → `Security Risk Check` → `OS Adapter Selection (Tier 1→2→3)` → `Dispatch Input/API` → `Verification Probe` → `Structured Outcome (Verified / Partial / Failed)`.

## 15. Permissions
- **macOS TCC:** `Accessibility`, `Automation (AppleEvents)` per target app, and `Screen Recording` (if Tier 3 visual fallback is used).
- **Security Tiers:** App launching/focus (low risk); typing into active apps or changing system settings (medium risk, confirmable); interacting with Terminal, password prompts, or security dialogs (restricted/explicit confirmation).

## 16. Security and Privacy
- **Protected Surfaces Blocklist:** Never type passwords, read keychain dialogs, or click OS permission prompts on the user's behalf (macOS TCC explicitly blocks synthetic clicks on security dialogs).
- **Emergency Kill Switch:** Instant keyboard abort stops any multi-step pointer/keyboard macro.
- **Prompt Injection Guard:** Screen text or webpage content cannot trigger synthetic clicks without user intent alignment and policy approval.

## 17. Dependencies
- Depends on: [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md), [AI Assistant and Intelligence](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md), [Screen Tools and Visual Intelligence](./FEATURE_SCREEN_TOOLS_AND_VISION.md) (for Tier 3).
- Depended on by: [Automation Engine](./FEATURE_AUTOMATION_ENGINE.md), [Media Control](./FEATURE_MEDIA_CONTROL.md), [Gaming Hub](./FEATURE_GAMING_HUB.md).

## 18. Error Handling
- Missing macOS TCC permission → detect error cleanly, explain exact System Settings pane needed, never fake click.
- Element not found in AX tree → attempt Tier 3 visual fallback only if allowed, otherwise inform user clearly.
- Verification mismatch → halt remaining steps in sequence and report exact state.

## 19. Performance Requirements
- Tier 1 app launch / window snap: < 300 ms.
- Tier 2 AX tree query on standard app: < 500 ms.
- Tier 3 vision fallback: bounded by `qwen3-vl:4b` inference (~1–4 s).

## 20. Testing and Acceptance Criteria
- Platform adapter tests with mocked OS trees + live macOS integration tests on Finder, TextEdit, and Safari/Chrome.
- Verification tests proving LUNA reports failure when target app ignores input or lacks Accessibility hooks.

## 21. Limitations
- **Explicit Non-Universality:** Custom-rendered UIs (games, WebGL/Canvas apps, some Electron or cross-platform frameworks without accessibility labels) cannot be reliably inspected via AX trees.
- **Linux Wayland:** Wayland restricts global window positioning and synthetic input injection compared to X11/macOS.
- **OS Security Prompts:** macOS/Windows secure desktop/UAC/TCC dialogs intentionally reject synthetic input.

## 22. Future Scope
- Per-app community/plugin semantic adapters for popular creative tools and IDEs (`FUTURE`).

## 23. Related Documentation
- [COMPUTER_CONTROL_ARCHITECTURE.md](../06_Computer_Control/COMPUTER_CONTROL_ARCHITECTURE.md)
- [OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](../06_Computer_Control/OS_INTEGRATION_MACOS_WINDOWS_LINUX.md)
- [APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md](../06_Computer_Control/APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md)
- [FEATURE_SCREEN_TOOLS_AND_VISION.md](./FEATURE_SCREEN_TOOLS_AND_VISION.md)
- [SECURITY_ARCHITECTURE.md](../09_Security_and_Privacy/SECURITY_ARCHITECTURE.md)

## 24. Decision Status
- Tiered escalation + explicit verification + non-universal control honesty: `PROPOSED` (Verification principle `CONFIRMED`)
- macOS-first OS target: `CONFIRMED` / `ACCEPTED DIRECTION` (`DEC-021`); specific OS bindings: `UNDECIDED`
