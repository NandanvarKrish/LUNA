# COMPUTER CONTROL ARCHITECTURE

> **Decision Status:** `PROPOSED` (Tiered Control Architecture) | `CONFIRMED` (Truthful Verification & Non-Universal Control Honesty)

---

## 1. Subsystem Overview

The **Computer Control Engine** translates authorized high-level desktop actions (launching apps, managing windows, toggling settings, interacting with UI controls, controlling media) into deterministic OS calls—while enforcing strict safety rails, emergency abort capability, and mandatory post-action verification.

---

## 2. The Four-Tier Action Escalation Ladder (`PROPOSED`)

LUNA never defaults to blind screen clicking when cleaner OS mechanisms exist:

```mermaid
flowchart TD
    ACT["Authorized Control Intent"] --> T1{"Tier 1: Native OS API / CLI / AppleEvents?"}
    T1 -->|Supported| EX1["Execute Deterministic API / Command"]
    T1 -->|Unsupported| T2{"Tier 2: Semantic Accessibility Tree\n(AXUIElement / UIA / AT-SPI)?"}
    T2 -->|Element Found| EX2["Invoke Semantic Action (AXPress / SetValue)"]
    T2 -->|Missing / Canvas App| T3{"Tier 3: Visual Grounding Approved?"}
    T3 -->|Yes| EX3["Vision Locate (qwen3-vl) + Synthetic Input"]
    T3 -->|No / Blocked| FAIL["Report Limitation Honestly"]
    EX1 --> VER["Tier 4: Post-Action Verification"]
    EX2 --> VER
    EX3 --> VER
    VER -->|Confirmed| OK["Return Verified State"]
    VER -->|Mismatch / Unclear| PARTIAL["Report Failed / Unverified Honestly"]
```

---

## 3. Core Architectural Invariants

1. **No Universal Control Claims:** LUNA documents explicitly that custom-rendered apps (games, WebGL canvases, DRM media windows, protected OS security/TCC/UAC prompts) cannot be universally automated.
2. **Pre-Action Safety Checks:** Every control tool passes through [Security & Permission Engine](../09_Security_and_Privacy/SECURITY_ARCHITECTURE.md) and checks against protected app/dialog blocklists.
3. **Emergency Abort (Kill Switch):** A dedicated global abort shortcut immediately terminates active synthetic input sequences and releases held modifier keys (`Cmd`, `Ctrl`, `Shift`, `Alt`).
4. **Post-Action Verification (`CONFIRMED`):** Every control action runs a state probe afterward (frontmost bundle ID, window bounds, element value, volume level, or before/after perceptual hash diff).

---

## 4. Related Documentation

- [FEATURE_COMPUTER_CONTROL.md](../02_Feature_Documentation/FEATURE_COMPUTER_CONTROL.md) — Full 24-section feature spec.
- [OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](./OS_INTEGRATION_MACOS_WINDOWS_LINUX.md) — Platform-specific APIs and permission differences.
- [APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md](./APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md) — Window, app, media, and settings adapters.
- [SCREEN_CAPTURE_OCR_AND_VISUAL_GROUNDING.md](../05_Vision_System/SCREEN_CAPTURE_OCR_AND_VISUAL_GROUNDING.md) — Tier 3 visual fallback mechanics.
- [PERMISSIONS_SANDBOXING_AND_AUDIT.md](../09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md) — Confirmation tiers for OS actions.
