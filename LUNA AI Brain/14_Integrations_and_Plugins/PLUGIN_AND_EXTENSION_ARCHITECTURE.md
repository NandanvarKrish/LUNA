# PLUGIN AND EXTENSION ARCHITECTURE

> **Decision Status:** `PROPOSED` / `FUTURE` (No Plugin API Exists Yet; Tier 3 Priority) | `UNDECIDED` (Sandbox Runtime & v1 Inclusion, `OQ-19`)

---

## 1. Subsystem Overview

The **Plugin and Tool Engine** provides a clean, capability-sandboxed extension model so LUNA can integrate with external developer tools, personal apps, and custom workflows without coupling third-party code to LUNA Core's trusted process or bypassing Security & Privacy.

---

## 2. Declarative Plugin Manifest (`PROPOSED`)

Every plugin lives in its own subdirectory and exposes a static manifest (`luna-plugin.json`) parsed *before* executing any plugin code:
- `id`, `name`, `version`, `min_luna_api_version`
- `entrypoint` (command / WASM module)
- `tools[]`: `{ name, description, input_schema, risk_tier }`
- `permissions_requested[]`: e.g., `["fs.read:~/Notes", "net.fetch:api.github.com", "secret:GITHUB_TOKEN"]`

---

## 3. Sandbox & Lifecycle Architecture

```mermaid
flowchart LR
    DISC["Plugin Discovery\n(Read Static Manifest)"] --> VER["Version & Schema Validator"]
    VER --> CONSENT["User Capability Consent UI"]
    CONSENT -->|Enabled| HOST["Isolated Plugin Host\n(Subprocess / MCP stdio / WASM)"]
    HOST <-->|Typed JSON-RPC + Timeouts| SEC["Security & Permission Engine"]
    SEC <--> CORE["LUNA Core Tool Registry"]
```

- **Isolation Options (`UNDECIDED`):**
  1. **Out-of-process JSON-RPC / MCP-compatible stdio servers** wrapped in OS sandbox profiles (`sandbox-exec` on macOS, restricted job objects/namespaces on Win/Linux) with hard memory/CPU timeouts.
  2. **WebAssembly (`wasmtime` / WASI)** for portable compute/API plugins with deterministic capability-based I/O.
- **Fault Containment:** Plugin crashes or timeouts never bring down LUNA Core, Voice Engine, or UI.

---

## 4. Related Documentation

- [FEATURE_PLUGIN_AND_EXTENSION_SYSTEM.md](../02_Feature_Documentation/FEATURE_PLUGIN_AND_EXTENSION_SYSTEM.md) — Complete 24-section feature specification.
- [PERMISSIONS_SANDBOXING_AND_AUDIT.md](../09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md) — Capability enforcement & audit trail.
- [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) — Plugin & Tool Engine placement.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-19`.
