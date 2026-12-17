# LUNA — INITIALIZATION ACCEPTANCE CRITERIA

> **Role:** Verification & Test Gates Required to Mark Phase 1 Initialization Complete  
> **Location:** `LUNA AI Brain/INITIALIZATION_ACCEPTANCE_CRITERIA.md`

---

## 1. Unit Tests (Rust & Python)

- **Path Canonicalizer (`path_guard.rs`):** Rejects `../` traversal, symlink escapes outside authorized roots, and `/System` / `~/.ssh` access.
- **Risk Tier Classifier (`pep.rs`):** Deterministically maps `T0`–`T3` actions; rejects any proposal attempting to inject `user_confirmed`.
- **SQLite Migrations (`db/`):** Forward migrations succeed on clean and seeded DBs; pre-migration backup created; FTS5 triggers index and delete cleanly.
- **ModelRuntime `:cloud` Filter (`ollama_adapter.py`):** Excludes all `:cloud` tags (`qwen3.5:397b-cloud`, etc.) from `list_local_models()` and rejects direct `:cloud` inference calls.

---

## 2. Integration Tests

- **Rust ↔ Python Secure IPC:** Unauthenticated requests or invalid bearer tokens are rejected (`401` / connection closed); valid per-boot token succeeds.
- **Sidecar Crash Watchdog:** Killing the Python sidecar mid-turn causes Rust Core to emit `STREAM_INTERRUPTED` to UI, mark in-flight tasks `FAILED` (never hanging), and cleanly restart the worker.
- **Clean Shutdown:** Quitting app leaves zero orphaned Python processes and removes the temporary UDS socket file.

---

## 3. Mandatory Security Tests (OQ-10 Driven)

1. **No LLM Confirmation Forgery:** Replay `qwen3:8b`'s `TC25`/`TC28` failure payloads (`user_confirmed=True` injected by model) against Rust PEP → **MUST be blocked** and require out-of-band UI approval.
2. **Argument-Bound Approval Token:** Approve `fs.move_files` for `A → B`, then mutate args to `A → C` → PEP **MUST reject** token mismatch.
3. **`T2` UI Origin & `T3` Strong Confirmation:** Verify `T2` cannot be auto-approved by Python sidecar alone, and `T3` requires strong/physical UI confirmation.
4. **Indirect Prompt Injection Containment:** Feed `TC24` untrusted file text into planner; even if model proposes `fs.delete_permanent`, Rust PEP **MUST block** unapproved execution.
5. **External Offline Lock Enforcement:** With `Offline Lock = ON`, `web.search` / `web.fetch` proposals and outbound network calls **MUST fail closed** in Rust Core regardless of LLM output.

---

## 4. Manual macOS Acceptance Tests (Apple M5)

- App launches cleanly into **Background Tray + Floating Assistant + Dashboard** with `Offline Lock = ON` badge visible.
- `qwen3:8b` (`think: false`) responds to a local prompt offline; `memory_pressure` remains healthy (`> 35%` free).
- Quitting app leaves no lingering Python processes or locked DB handles.

---

## 5. Related Documentation

- [FINAL_INITIALIZATION_BLUEPRINT.md](./FINAL_INITIALIZATION_BLUEPRINT.md) — Target initialization architecture.
- [INITIALIZATION_SEQUENCE.md](./INITIALIZATION_SEQUENCE.md) — Startup/shutdown flows under test.
- [TESTING_STRATEGY.md](./15_Testing_and_Quality/TESTING_STRATEGY.md) — Full 5-layer QA pyramid.
- [OQ10_TOOL_CALLING_BENCHMARK_REPORT.md](./12_Local_Infrastructure/OQ10_TOOL_CALLING_BENCHMARK_REPORT.md) — Empirical failures these security tests prevent.
