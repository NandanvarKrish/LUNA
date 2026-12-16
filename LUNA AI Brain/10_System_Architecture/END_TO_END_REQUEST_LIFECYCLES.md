# END-TO-END REQUEST LIFECYCLES

> **Decision Status:** `PROPOSED` (Conceptual Execution Flows Across Subsystems)

---

## 1. Lifecycle A: Voice Request with Tool Execution & Verification

```mermaid
sequenceDiagram
    actor User
    participant Voice as 5. Voice Engine
    participant Core as 2. LUNA Core
    participant Mem as 7/8. Memory & RAG
    participant AI as 3/4. AI & Model Runtime
    participant Sec as 14. Security Engine
    participant Files as 11. File Engine
    participant UI as 1. Desktop UI

    User->>Voice: Wake word / PTT + "Move tax PDFs to Taxes folder"
    Voice->>UI: State = Listening (live mic indicator)
    Voice->>Voice: DeepFilterNet + Silero VAD + Local STT
    Voice->>Core: Transcript + audio_mode=true
    Core->>Mem: Fetch relevant path context & prefs
    Mem-->>Core: Context chunks
    Core->>AI: Reason & plan (respecting 16GB RAM budget)
    AI-->>Core: Tool Proposal: fs.move_files(preview=true)
    Core->>Sec: Check policy (T1 batch move)
    Sec-->>UI: Show Dry-Run Preview Card (3 PDFs -> ~/Documents/Taxes)
    User->>UI: Click Approve
    UI->>Sec: Signed Approval Token
    Sec->>Files: Execute move + log undo journal
    Files->>Files: Verify destination files exist
    Files-->>AI: Verified(moved=3, failed=0)
    AI-->>Core: Concise truthful spoken summary
    Core->>Voice: Stream TTS audio (managing LLM/TTS RAM)
    Voice-->>User: Speaks "Moved 3 tax PDFs to Documents/Taxes."
```

---

## 2. Lifecycle B: Screen-Based Assistance (Vision + Coding Model Swap)

1. User triggers *"Why is this terminal build failing?"* via hotkey/chat.
2. **Vision Engine** verifies Screen Recording TCC & confirms Terminal is not on sensitive-app blocklist → captures active Terminal window via `mss` / `ScreenCaptureKit`.
3. **Model Runtime** checks 16 GB RAM: loads `glm-ocr:latest` (2.7 GB) or `qwen3-vl:4b` (3.3 GB) → extracts error text → **wipes raw screenshot from RAM**.
4. **AI Intelligence** checks if `qwen2.5-coder:7b` (4.7 GB) or `qwen3.5:9b` (7.6 GB) is needed; if `9b` is chosen, Runtime unloads VLM first to keep resident models ≤ 2 and RAM safe.
5. AI synthesizes root cause grounded in observed OCR text and streams explanation to UI.

---

## 3. Lifecycle C: Scheduled Automation with Failure & Recovery

1. Scheduler triggers *"Weekly Downloads Summary"* → **Automation Engine** checks `System Monitoring` (defers if user is in active voice session or battery critical).
2. Runs read-only file scan (`T0`), summarizes new files locally, hits a `T1/T3` cleanup step → suspends into `WAITING_APPROVAL` and pushes desktop notification.
3. If an individual file is locked by another process, runner records `PARTIAL_FAILURE` in `automation_runs`, retries transient locks per policy, and reports exact skipped files honestly.

---

## 4. Lifecycle D: Offline Memory Retrieval

1. User asks *"What did we decide about local storage?"*
2. **Knowledge Retrieval Engine** queries SQLite `FTS5` + `sqlite-vec` in parallel → fuses via RRF → returns top chunks tagged with source file & timestamp.
3. **AI Intelligence** answers strictly from retrieved chunks with clickable `file://` links—zero network calls made.

---

## 5. Related Documentation

- [SYSTEM_ARCHITECTURE.md](./SYSTEM_ARCHITECTURE.md) — Subsystem architecture overview.
- [SUBSYSTEM_RESPONSIBILITIES_AND_INTERFACES.md](./SUBSYSTEM_RESPONSIBILITIES_AND_INTERFACES.md) — Subsystem contracts.
- [OBSERVABILITY_LOGGING_AND_RELIABILITY.md](../15_Testing_and_Quality/OBSERVABILITY_LOGGING_AND_RELIABILITY.md) — Tracing request IDs across these lifecycles.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — Model loading/unloading lifecycle in Lifecycle B.
