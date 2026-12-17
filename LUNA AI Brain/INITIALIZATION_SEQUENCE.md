# LUNA — INITIALIZATION SEQUENCE

> **Role:** Deterministic Startup, Bootstrap, Runtime, and Shutdown Sequence Specification  
> **Location:** `LUNA AI Brain/INITIALIZATION_SEQUENCE.md`  
> **Applies To:** Phase 1 Foundation (`DEC-023`)

---

## 1. Initialization Dependency Order

1. **Host Process & Single-Instance Lock (Rust Core):**
   - Acquire single-instance app lock; load `config/default.toml` merged with user TOML overrides.
   - Initialize rotated local JSONL logger (`100 MB` cap, secrets/transcripts redacted).
2. **Local Storage & Database Bootstrap (Rust Core):**
   - Ensure App Support directory exists (`chmod 0700`).
   - Run `PRAGMA quick_check` on `luna.db`; if migrating, create pre-migration backup (`luna.db.bak-<ver>`).
   - Enable `PRAGMA journal_mode = WAL`, `PRAGMA foreign_keys = ON`, and execute numbered SQL migrations (including FTS5 virtual tables).
3. **Security & Offline Lock Initialization (Rust Core):**
   - Load `permission_grants`, canonical path allowlists/deny-lists, and **`Offline Lock = ON`** (`DEC-024`).
   - Bind macOS Keychain access; verify/probe macOS TCC status (non-blocking).
4. **System Telemetry & Tray/UI Bootstrap (Rust + Tauri 2):**
   - Start `memory_pressure` & RAM/CPU monitor; configure hotkeys and tray icon.
   - Initialize Tauri 2 webview windows (Dashboard + Floating Assistant) with strict CSP.
5. **Secure IPC & Python Sidecar Bootstrap (Rust → Python):**
   - Generate a per-boot **256-bit cryptographic IPC secret** and create a `0700`-scoped Unix Domain Socket (or `127.0.0.1` loopback port with bearer token passed via stdin/env).
   - Spawn Python sidecar; wait for `/health` handshake within timeout; attach parent-death watchdog.
6. **Model Runtime Initialization (Python Sidecar):**
   - Probe local Ollama (`127.0.0.1:11434`, never `0.0.0.0`).
   - Query `/api/tags` and **filter out all `:cloud` tags** (`DEC-011`).
   - Register verified local models (`qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest`, `qwen3.5:9b`) with `think: false` default for interactive turns and `1–2` residency cap (`DEC-010`).

---

## 2. Bootstrap Sequence Diagram

```mermaid
sequenceDiagram
    participant OS as macOS
    participant Rust as Rust Core (Tauri Host)
    participant DB as SQLite WAL + FTS5
    participant UI as React/TS WebView
    participant Py as Python Sidecar
    participant Ol as Ollama (127.0.0.1)

    Rust->>Rust: 1. Single-instance lock + TOML config + Logger
    Rust->>DB: 2. Backup + WAL + Migrations
    Rust->>Rust: 3. Init T0-T3 PEP + Offline Lock = ON
    Rust->>UI: 4. Mount Tray, Hotkeys, Floating & Dashboard
    Rust->>Py: 5. Spawn Sidecar + Per-Boot Token + UDS
    Py-->>Rust: Handshake Ready (token verified)
    Py->>Ol: 6. Probe 127.0.0.1:11434 + Filter :cloud tags
    Ol-->>Py: Local Model Inventory Ready
    Rust-->>UI: System Ready Event (Offline Lock = ON)
```

---

## 3. Secure Shutdown Sequence

1. User triggers Quit → Rust emits `SHUTDOWN` over IPC to Python sidecar.
2. Python cancels active streams, unloads resident Ollama models (`keep_alive: 0`) if requested, and exits cleanly.
3. Rust restores any ducked system media volume, releases any held synthetic modifier keys, checkpoints SQLite WAL (`PRAGMA wal_checkpoint(TRUNCATE)`), removes UDS socket file, and terminates sidecar if unresponsive after grace timeout (3 s).

---

## 4. Related Documentation

- [FINAL_INITIALIZATION_BLUEPRINT.md](./FINAL_INITIALIZATION_BLUEPRINT.md) — Repository layout & security architecture.
- [INITIALIZATION_ACCEPTANCE_CRITERIA.md](./INITIALIZATION_ACCEPTANCE_CRITERIA.md) — Startup/shutdown & PEP acceptance tests.
- [INITIALIZATION_READINESS_CHECKLIST.md](./INITIALIZATION_READINESS_CHECKLIST.md) — Pre-code gate checklist.
- [END_TO_END_REQUEST_LIFECYCLES.md](./10_System_Architecture/END_TO_END_REQUEST_LIFECYCLES.md) — Runtime request flows.
