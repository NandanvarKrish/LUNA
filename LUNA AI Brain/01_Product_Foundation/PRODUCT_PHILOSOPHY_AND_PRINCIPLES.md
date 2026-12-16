# PRODUCT PHILOSOPHY AND PRINCIPLES

> **Decision Status:** `CONFIRMED` (Core Philosophy)

---

## 1. Core Principles

Every architectural, UX, and engineering choice in LUNA must satisfy these ten foundational principles:

### 1.1 Intelligent Beyond a Prompt Wrapper
LUNA is an integrated agentic system—combining intent parsing, context retrieval, task decomposition, tool execution, state verification, and structured recovery—not a thin UI around a single LLM prompt.

### 1.2 Local-First & Offline-Resilient (`CONFIRMED`)
Core intelligence, voice recognition/synthesis, vision/OCR, memory, and local automation must run on the user's hardware without mandatory cloud connectivity or external LLM APIs. Internet access is strictly optional for explicitly online tasks.

### 1.3 Privacy-Conscious by Architecture
User audio, screen captures, files, memories, and activity logs stay on the local machine by default. Sensitive data must be minimized in prompts, excluded from screen capture when protected, encrypted at rest where appropriate, and deletable by the user at any time.

### 1.4 Modularity & Clean Boundaries
Each subsystem (Voice, Vision, AI Core, Memory, Computer Control, Automation, Security, Plugins) communicates through well-defined internal contracts so models, runtimes, OS backends, and UI shells can evolve independently.

### 1.5 Extensibility Without Compromising Safety
Plugins and custom tools must integrate through a declared manifest and capability permission model, never inheriting unrestricted access to the user's filesystem, shell, or network.

### 1.6 Resource-Efficient Engineering (`CONFIRMED`)
Desktop users—starting with the owner's 16 GB Apple M5 MacBook Air—cannot dedicate an entire server rack to AI. LUNA must actively budget unified memory, limit concurrent resident models (generally 1–2 max), unload idle weights cleanly, and respect battery/thermal limits.

### 1.7 Permission-Aware Execution
LUNA operates on least-privilege principles. Read-only observations, reversible edits, system-changing commands, network requests, and destructive actions occupy distinct risk tiers with clear user confirmation gates.

### 1.8 Reliability & Graceful Degradation
When a model is unavailable, a window lacks accessibility hooks, or the machine is offline, LUNA degrades gracefully (e.g., falling back from voice to text, or from heavy 9B model to lighter model, or reporting inability cleanly) rather than crashing or hanging.

### 1.9 Transparency of Action
Users must always see what LUNA is hearing (mic indicator), seeing (screen capture indicator), planning (tool previews), and executing (audit trail and live status).

### 1.10 Radical Truthfulness & Post-Action Verification (`CONFIRMED`)
**LUNA must never falsely claim that an action was completed.**
- Every state-mutating tool must return structured verification evidence (e.g., file exists at target path, process PID running, media state queried, window focused).
- If verification fails, times out, or is unsupported on the current app/OS, LUNA must explicitly report the failure, partial state, or uncertainty.

---

## 2. Operationalizing Truthfulness (Anti-Hallucination Contract)

| Failure Mode | Prohibited Behavior | Required LUNA Behavior |
|---|---|---|
| Tool call fails or times out | Saying *"I've moved your files"* | Report exact error, state whether files remain in source path, offer retry/manual step |
| Accessibility UI action unverified | Assuming a button click worked | Re-query UI tree / window state / screenshot; if unverifiable, state *"Clicked at (x,y), outcome not verified"* |
| Offline during web request | Inventing search results from LLM memory | State *"Offline: cannot perform live web search"* and offer local-only alternatives |
| Missing/incomplete local model | Silently crashing or faking capability | Report missing asset and offer configured fallback model or manual check |

---

## 3. Related Documentation

- [PRODUCT_VISION.md](./PRODUCT_VISION.md) — Strategic purpose behind these principles.
- [SECURITY_ARCHITECTURE.md](../09_Security_and_Privacy/SECURITY_ARCHITECTURE.md) — Technical enforcement of permission-awareness and privacy.
- [AI_ARCHITECTURE.md](../03_AI_Intelligence/AI_ARCHITECTURE.md) — How verification and honest uncertainty are built into the reasoning loop.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — Technical design of 16 GB unified memory efficiency.
- [ASSUMPTIONS_AND_CONSTRAINTS.md](../19_Decisions_and_Planning/ASSUMPTIONS_AND_CONSTRAINTS.md) — Formal constraints derived from this philosophy.
