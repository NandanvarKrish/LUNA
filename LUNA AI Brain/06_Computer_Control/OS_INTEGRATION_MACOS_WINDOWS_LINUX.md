# OS INTEGRATION: MACOS, WINDOWS, AND LINUX

> **Decision Status:** `CONFIRMED` / `ACCEPTED DIRECTION` (macOS-First Target, `DEC-021`) | `PROPOSED` (Cross-Platform Adapter Design) | `FUTURE` (Windows & Linux Rollout)

---

## 1. Platform Adapter Abstraction

LUNA isolates OS-specific code behind a uniform `OSControlAdapter` interface so LUNA Core and AI Intelligence remain platform-agnostic. Per `DEC-021` (`CONFIRMED` / `ACCEPTED DIRECTION`), LUNA targets **macOS first** (matching the **Apple M5, macOS 27.0.1** dev/benchmark baseline), with Windows and Linux adapters planned for future cross-platform expansion.

---

## 2. Platform Comparison Matrix

| Capability | macOS (Primary Dev OS) | Windows (`PROPOSED` Target) | Linux (`PROPOSED` Target) |
|---|---|---|---|
| **Native Scripting / IPC** | **AppleScript / JXA** (`osascript`), `NSWorkspace`, `open` | **PowerShell**, Win32 / COM | **D-Bus**, `xdg-open`, systemd/desktop portals |
| **Accessibility Tree** | **`AXUIElement`** (`ApplicationServices.framework`) | **Windows UI Automation (UIA)** | **AT-SPI2** (`pyatspi` / `atspi`) |
| **Synthetic Input** | **`CGEvent`** (`Quartz`) / `PyAutoGUI` | **`SendInput`** (Win32) / `PyAutoGUI` | X11 (`xdotool`) vs Wayland (`ydotool`/libei portal limits) |
| **Screen Capture** | **`ScreenCaptureKit`** / `CGWindowList` / `mss` | Desktop Duplication API / `mss` | X11 (`mss`) / Wayland PipeWire Portal |
| **Media Control** | AppleScript (Music/Spotify), CoreAudio, MediaRemote caveats | Global SMTC (`winsdk`) + CoreAudio (`pycaw`) | **MPRIS2** over D-Bus + `wpctl`/`pactl` |
| **OS Permission Gate** | **TCC** (Accessibility, Screen Recording, Automation, Mic, Files) | UAC (Admin isolation blocks input into elevated windows) | Wayland compositor security portals (no silent global input/capture) |

---

## 3. Critical OS-Specific Constraints

### 3.1 macOS TCC & App Signing
- macOS enforces **Transparency, Consent, and Control (TCC)** per signed app binary. During development (unsigned or changing Python binaries), TCC grants can silently reset unless properly code-signed or bundled inside a stable `.app` / Tauri host.
- **Secure Input:** When password fields or macOS security dialogs are active, macOS enables Secure Event Input, blocking synthetic keystrokes by design. LUNA must detect this and ask the user to type credentials manually.

### 3.2 Windows UIPI (User Interface Privilege Isolation)
- A standard-privilege LUNA process cannot send synthetic input to an Administrator-elevated window (e.g., Task Manager or elevated installer) without elevation. LUNA must detect elevation mismatches and report clearly.

### 3.3 Linux X11 vs Wayland
- On **Wayland**, global window positioning, reading arbitrary active window titles, and synthetic global input injection are intentionally restricted by the compositor for security. LUNA must query `$XDG_SESSION_TYPE` and gracefully degrade unsupported actions on Wayland.

---

## 4. Related Documentation

- [COMPUTER_CONTROL_ARCHITECTURE.md](./COMPUTER_CONTROL_ARCHITECTURE.md) — Tiered control escalation.
- [APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md](./APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md) — Concrete adapters built on these APIs.
- [FEATURE_COMPUTER_CONTROL.md](../02_Feature_Documentation/FEATURE_COMPUTER_CONTROL.md) — Feature specification.
- [PACKAGING_DISTRIBUTION_AND_UPDATES.md](../17_Deployment_and_Maintenance/PACKAGING_DISTRIBUTION_AND_UPDATES.md) — Code-signing & notarization impact on macOS TCC.
- [MASTER_PLAN.md](../MASTER_PLAN.md) — Consolidated macOS-first OS integration strategy.
- [DECISION_LOG.md](../19_Decisions_and_Planning/DECISION_LOG.md) — `DEC-021` (macOS-first target).
