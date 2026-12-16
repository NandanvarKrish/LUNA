# Feature: Plugin and Extension System

## 1. Overview
The **Plugin and Extension System** provides a structured, security-sandboxed architecture for extending LUNA with new tools, app integrations, automation triggers, and domain skills—without modifying LUNA Core or granting third-party code unrestricted OS access. *(Note: No plugin API currently exists; this specification defines the proposed design.)*

## 2. Purpose
To enable LUNA's capabilities to grow cleanly—whether built by the LUNA team, the project owner's custom scripts, or future community developers—while maintaining strict permission boundaries, version stability, and fault isolation.

## 3. Problem Statement
Hardcoding every app integration (Notion, GitHub, Spotify, custom scripts, smart home) into LUNA Core creates coupling and bloat, yet importing arbitrary Python/JS modules directly into the main process allows buggy or malicious extensions to crash LUNA or steal user data.

## 4. Goals
- Define a clean, declarative **Plugin Manifest** (`plugin.json` / `luna-plugin.toml`) declaring tools, schemas, and required permissions.
- Run third-party plugins in **isolated out-of-process sandboxes** (or WASM/containerized subprocesses), never inside the trusted Security Engine process.
- Guarantee **fail-safe lifecycle management** (install, enable, disable, crash restart, clean uninstall).

## 5. Detailed Functionality
- **Plugin Architecture & Registration:** Declarative tool definitions (name, description, JSON Schema parameters, risk tier) registered into LUNA Core's Tool Registry.
- **Extension Discovery:** Scan designated local plugin directory (e.g., `~/Library/Application Support/LUNA/plugins/`), verify manifest schema, and surface installed extensions in UI.
- **Tool Integration:** Expose plugin tools seamlessly to [AI Assistant and Intelligence](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md) and [Automation Engine](./FEATURE_AUTOMATION_ENGINE.md).
- **Plugin Permissions:** Explicit capability grants at install/enable time (`net.domain:api.github.com`, `fs.read:~/Projects`, `env.secret:GITHUB_TOKEN`). Plugins cannot access unlisted paths or domains.
- **Version Compatibility:** Semantic versioning (`min_luna_core_version`, `api_version`) checked before loading to prevent silent breakage across updates.
- **Plugin Lifecycle:** States: `Discovered` → `PendingApproval` → `Enabled` → `Running` / `Suspended` → `Disabled` / `Uninstalled`.
- **Plugin Isolation & Resource Limits:** Separate subprocess/WASM sandbox with CPU/RAM caps, IPC timeouts, and automatic crash containment.
- **Third-Party Integrations:** Standardized bridge (potentially compatible with **MCP — Model Context Protocol** or structured JSON-RPC over stdio, `PROPOSED` option) for external tools.

## 6. User Experience
- **Extensions Manager Panel:** Browse local plugins, inspect requested permissions *before* enabling (like mobile/browser permission prompts), view crash logs, and toggle plugins on/off instantly.

## 7. Voice Interaction
- *"List my active plugins"*
- *"Disable the GitHub plugin"*
- *"Use my custom Obsidian plugin to create a daily note"* (once enabled and tool-registered).

## 8. Text and Visual Interaction
- Manifest permission review modal during plugin install, health status indicator (`Healthy`, `Timed Out`, `Permission Denied`), and per-plugin audit filter.

## 9. Internal Working Mechanism
1. **Discovery:** Plugin Manager reads `manifest.json` without executing plugin code yet.
2. **Validation & Consent:** Validates API version, tool schemas, and presents requested capabilities to the user.
3. **Host Launch & IPC:** Spawns plugin in an isolated worker process (e.g., JSON-RPC over stdio or local socket) with scoped environment/OS sandbox (`sandbox-exec`/restricted subprocess/WASM).
4. **Execution:** When AI Intelligence calls a plugin tool, **Security Engine** verifies user policy → forwards typed JSON args to plugin IPC → enforces timeout → validates returned schema → feeds observation back to AI.

## 10. Architecture
Implements the **Plugin and Tool Engine** subsystem, tightly governed by **Security and Permission Engine** and **LUNA Core**. See [PLUGIN_AND_EXTENSION_ARCHITECTURE.md](../14_Integrations_and_Plugins/PLUGIN_AND_EXTENSION_ARCHITECTURE.md) and [PERMISSIONS_SANDBOXING_AND_AUDIT.md](../09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md).

## 11. Required Components
- Manifest Schema Validator
- Plugin Discovery & Version Compatibility Checker
- Capability Consent Manager
- Isolated IPC Runtime Host (JSON-RPC / MCP-style stdio or WASM)
- Watchdog & Crash Containment Supervisor

## 12. AI Models and Runtime
- Plugins themselves are deterministic tool providers; they do not load independent 7 GB LLMs unless routed cleanly through LUNA Core's Model Runtime API (with resource governor approval).

## 13. Technologies and Libraries
- Candidate protocols/runtimes (`UNDECIDED`): JSON-RPC 2.0 over stdio, **Model Context Protocol (MCP)** local server compatibility, or WebAssembly (`wasmtime`) for portable sandboxed plugins.

## 14. Data Flow
`Plugin Manifest` → `User Permission Approval` → `Sandboxed Subprocess` ↔ `JSON-RPC IPC` ↔ `Security Engine + LUNA Core` ↔ `AI Intelligence`.

## 15. Permissions
- **Zero Implicit Trust:** Newly discovered plugins start `Disabled` with zero permissions.
- Every sensitive call inside a plugin still respects LUNA's confirmation rules if the plugin requests high-risk actions.

## 16. Security and Privacy
- Plugins cannot read LUNA's SQLite database, Keychain secrets, or other plugins' private storage unless explicitly scoped.
- Secrets (API keys) are stored in LUNA's OS Keychain store and injected only for the specific plugin's declared domain/process.
- Plugin stdout/stderr and tool outputs are treated as untrusted data (defending against malicious plugin prompt injection).

## 17. Dependencies
- Depends on: [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md), [LUNA Core](../10_System_Architecture/SYSTEM_ARCHITECTURE.md).
- Extends: [AI Assistant and Intelligence](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md), [Automation Engine](./FEATURE_AUTOMATION_ENGINE.md).

## 18. Error Handling
- Plugin crash or infinite hang → IPC timeout kills/restarts worker safely without crashing LUNA Core or Voice Engine; error reported cleanly to user.
- Incompatible plugin version → disable cleanly with clear upgrade message.

## 19. Performance Requirements
- Idle plugin overhead: 0 MB if lazy-spawned on first tool call (`PROPOSED`).
- Tool call IPC overhead: < 20 ms round-trip.

## 20. Testing and Acceptance Criteria
- Sandbox escape tests verifying a test plugin cannot read unauthorized paths (`~/.ssh`) or write to LUNA's policy DB.
- Crash-isolation test proving a segfaulting/hanging plugin leaves LUNA Core responsive.

## 21. Limitations
- **Greenfield Status:** No plugin API or SDK exists yet; third-party ecosystem support is a Tier 3 / `FUTURE` milestone after Core stabilization.
- Pure OS-level process sandboxing differs significantly across macOS, Windows, and Linux.

## 22. Future Scope
- Verified/signed community plugin directory; MCP server import wizard; WASM-based cross-platform plugins (`FUTURE`).

## 23. Related Documentation
- [PLUGIN_AND_EXTENSION_ARCHITECTURE.md](../14_Integrations_and_Plugins/PLUGIN_AND_EXTENSION_ARCHITECTURE.md)
- [PERMISSIONS_SANDBOXING_AND_AUDIT.md](../09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md)
- [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md)
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) (`OQ-19`)

## 24. Decision Status
- Conceptual plugin architecture & sandboxing requirements: `PROPOSED` / `FUTURE` (Tier 3 priority)
- Sandbox mechanism (Subprocess/MCP vs WASM) and v1 inclusion (`OQ-19`): `UNDECIDED`
