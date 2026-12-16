# PERMISSIONS, SANDBOXING, AND AUDIT

> **Decision Status:** `PROPOSED` (Capability Model & Audit Design) | `UNDECIDED` (Default Session-Trust Options `OQ-17`, Plugin Sandbox Runtime `OQ-19`)

---

## 1. Capability-Based Permission Model

Instead of coarse all-or-nothing access, every action and plugin operates on explicit **Capability Grants**:
- `fs.read:<canonical_root>` / `fs.write:<canonical_root>` / `fs.trash:<canonical_root>`
- `os.app.launch` / `os.window.manage` / `os.ax.interact` / `os.input.synthetic`
- `screen.capture:<mode>` (restricted by sensitive-app blacklist)
- `net.search` / `net.fetch:<domain|*>` / `net.browser`
- `pkg.read` / `pkg.mutate` (always `T3` confirmation)
- `memory.read` / `memory.write` / `memory.delete`

Grants carry a lifecycle scope: **`Once`**, **`Session`**, **`Persistent`**, or **`Revoked`**. Users can revoke any persistent grant in one click.

---

## 2. Host OS Permission Integration (macOS TCC Focus)

On macOS, LUNA must gracefully track and surface native **TCC (Transparency, Consent, and Control)** states:
- **Microphone:** Required for Voice Engine.
- **Accessibility:** Required for Tier 2 `AXUIElement` control and global shortcuts.
- **Screen Recording:** Required for Screen Tools & Visual Intelligence.
- **Automation (AppleEvents):** Prompted per target app (e.g., Finder, Spotify, Music).
- **Files & Folders:** Scoped user directories (`Downloads`, `Documents`, `Desktop`).

If any TCC permission is missing, LUNA never silently retries in a loop or fakes success; it reports the exact missing macOS privacy toggle and continues operating all unaffected subsystems.

---

## 3. Process Isolation & Sandboxing

1. **Frontend vs Core Separation:** The Desktop UI renderer has **zero direct filesystem or shell access**; it communicates exclusively over typed IPC commands with LUNA Core.
2. **Plugin Subprocess Isolation:** Third-party plugins run out-of-process (subprocess with restricted env/OS sandbox or WASM), communicate via typed JSON-RPC/MCP messages, and hold no direct handle to LUNA's SQLite DB or Keychain.
3. **Browser Isolation:** Playwright browser tasks run in a dedicated isolated LUNA browser profile, separate from the user's personal Safari/Chrome cookies and passwords.

---

## 4. Tamper-Evident Local Audit Log

Every attempted, approved, denied, and verified action writes an append-only row to `audit_log`:
- `audit_id`, `timestamp_utc`
- `initiator` (`user_voice` | `user_text` | `automation:<id>` | `plugin:<id>`)
- `tool_id`, `args_redacted_json`, `risk_tier`
- `policy_decision` (`auto_allowed` | `user_approved` | `user_denied` | `policy_blocked`)
- `execution_status` (`verified` | `partial` | `failed` | `unverified`)

Users can inspect, filter, export, or purge audit logs per privacy controls.

---

## 5. Related Documentation

- [SECURITY_ARCHITECTURE.md](./SECURITY_ARCHITECTURE.md) — Core zero-trust enforcement flow.
- [PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md](./PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md) — Threat vectors & data lifecycle.
- [PLUGIN_AND_EXTENSION_ARCHITECTURE.md](../14_Integrations_and_Plugins/PLUGIN_AND_EXTENSION_ARCHITECTURE.md) — Plugin manifest & sandbox specifics.
- [OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](../06_Computer_Control/OS_INTEGRATION_MACOS_WINDOWS_LINUX.md) — TCC, UIPI, and Wayland security boundaries.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-17` and `OQ-19`.
