# TRANSPARENCY, CONFIRMATION, AND FEEDBACK UX

> **Decision Status:** `CONFIRMED` (Truthfulness, Permission-Awareness) | `PROPOSED` (UX Patterns for Previews, Progress & Errors)

---

## 1. Core UX Rule: Make Every Action Inspectable

Users trust a local AI desktop system only when they can **see what it is sensing, understand what it plans to change, approve risky actions cleanly, and verify real results**.

---

## 2. Standard UI Feedback Patterns (`PROPOSED`)

### 2.1 Live Execution Trace Pills
Every non-trivial turn renders collapsible step badges:
`[Searching Notes (3 hits)]` → `[Proposing Move (4 files)]` → `[Awaiting Approval]` → `[Verified: 4 moved]`.

### 2.2 Action Preview & Confirmation Cards (`T1` Batch / `T2` / `T3`)
Confirmation prompts must never show vague text like *"Allow LUNA to run action?"*. Every card displays:
- **Risk Badge:** `Reversible` (`T1`), `System / Network` (`T2`), or `Destructive / Privileged` (`T3`).
- **Exact Target & Diff:** e.g., exact source → destination paths, exact `brew upgrade ffmpeg` command, or target app/button name.
- **Scoped Choices:** `Approve Once`, `Approve for This Folder / Session` (only where policy allows), or `Deny`.
- **Emergency Stop:** Prominent `Cancel / Abort` button + `Esc` hotkey during execution.

### 2.3 Truthful Failure & Uncertainty States (`CONFIRMED`)
- **Verified Success (Green):** Outcome confirmed via post-action probe.
- **Unverified / Partial (Amber):** Explicitly states what completed and what could *not* be verified (e.g., *"Clicked Export; window state did not change — please check manually"*).
- **Blocked / Failed (Red):** Reports exact cause (`Offline Lock active`, `macOS Screen Recording permission missing`, `File locked`) with actionable next step.

---

## 3. Related Documentation

- [PRODUCT_PHILOSOPHY_AND_PRINCIPLES.md](../01_Product_Foundation/PRODUCT_PHILOSOPHY_AND_PRINCIPLES.md) — Truthfulness mandate.
- [SECURITY_ARCHITECTURE.md](../09_Security_and_Privacy/SECURITY_ARCHITECTURE.md) — Risk tiers driving confirmation UI.
- [DESKTOP_UX_AND_INTERACTION_MODES.md](./DESKTOP_UX_AND_INTERACTION_MODES.md) — Where these cards render.
- [PERSONALITY_AND_CONVERSATION_DESIGN.md](../03_AI_Intelligence/PERSONALITY_AND_CONVERSATION_DESIGN.md) — Spoken vs visual confirmation phrasing.
