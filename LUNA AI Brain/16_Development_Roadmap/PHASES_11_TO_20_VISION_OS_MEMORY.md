# PLANNING PHASES 11 TO 20: VISION, OS CONTROL, AUTOMATION, AND MEMORY

> **Decision Status:** `PROPOSED` (Planning Roadmap Phases 11–20)

---

### Phase 11: Vision and Screen Intelligence
- **Modules:** Screen/window/region capture (`mss` / `ScreenCaptureKit`), Retina DPI scaling, `glm-ocr:latest`, `qwen3-vl:4b`, sensitive-app blocklist.
- **Goals:** Design accurate, ephemeral on-demand screen reading and UI grounding without background surveillance.
- **Required Decisions:** `OQ-18` (Automatic sensitive-app blacklist defaults), capture backend selection.
- **Dependencies:** Phases 07, 09.
- **Expected Deliverables:** Approved [VISION_ARCHITECTURE.md](../05_Vision_System/VISION_ARCHITECTURE.md) & [SCREEN_CAPTURE_OCR_AND_VISUAL_GROUNDING.md](../05_Vision_System/SCREEN_CAPTURE_OCR_AND_VISUAL_GROUNDING.md).
- **Completion Criteria:** DPI mapping math, volatile RAM wipe policy, and VLM/LLM swap rules documented.

### Phase 12: Operating-System Integration
- **Modules:** Cross-platform OS adapter contracts for macOS (`AppleScript/JXA`, `AXUIElement`, TCC), Windows (`PowerShell`, `UIA`), and Linux (`D-Bus`, `AT-SPI`, Wayland caveats).
- **Goals:** Separate platform-specific OS drivers from LUNA Core cleanly.
- **Required Decisions:** Validate macOS-first TCC/signing workflow (`DEC-021`) and defer Windows/Linux adapter rollout milestones (`FUTURE`).
- **Dependencies:** Phase 02.
- **Expected Deliverables:** Approved [OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](../06_Computer_Control/OS_INTEGRATION_MACOS_WINDOWS_LINUX.md).
- **Completion Criteria:** TCC/UIPI/Wayland limits explicitly accounted for without false cross-platform promises.

### Phase 13: Computer Control Engine
- **Modules:** 4-tier escalation ladder (Native API → Accessibility Tree → Visual Grounding → Verification), window/app/media ports, emergency kill switch.
- **Goals:** Enable reliable, verifiable desktop control without claiming universal GUI control.
- **Required Decisions:** Default confirmation rules for typing/clicking into arbitrary apps.
- **Dependencies:** Phases 11–12.
- **Expected Deliverables:** Approved [COMPUTER_CONTROL_ARCHITECTURE.md](../06_Computer_Control/COMPUTER_CONTROL_ARCHITECTURE.md) & [APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md](../06_Computer_Control/APPLICATION_AND_MEDIA_CONTROL_INTERFACES.md).
- **Completion Criteria:** Post-action verification probes specified for every control interface.

### Phase 14: File and Data Management
- **Modules:** Path canonicalizer, dry-run mutation planner, Trash-first deletion, undo journal, multi-stage duplicate detection, PDF/DOCX extraction (`PyMuPDF` license check vs `pypdfium2`).
- **Goals:** Deliver safe local file utilities and document parsing offline.
- **Required Decisions:** Resolve `PyMuPDF` AGPL vs MIT licensing compatibility; confirm default authorized folders.
- **Dependencies:** Phases 04, 11.
- **Expected Deliverables:** Approved [FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md](../07_Automation_Engine/FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md).
- **Completion Criteria:** Path-traversal guard, collision rules, and legal library check completed.

### Phase 15: Automation Engine
- **Modules:** Declarative workflow schema, NL-to-workflow compiler, cron/file/OS triggers, DAG runner, approval checkpoints, crash recovery.
- **Goals:** Support reliable local background workflows with human-in-the-loop safety.
- **Required Decisions:** Scheduler & file-watcher libraries; missed-run wake policy.
- **Dependencies:** Phases 08, 13, 14.
- **Expected Deliverables:** Approved [AUTOMATION_ARCHITECTURE.md](../07_Automation_Engine/AUTOMATION_ARCHITECTURE.md) & [WORKFLOW_EXECUTION_AND_TRIGGERS.md](../07_Automation_Engine/WORKFLOW_EXECUTION_AND_TRIGGERS.md).
- **Completion Criteria:** State machine handles cancellation, retries, and resource yielding to foreground voice.

### Phase 16: Productivity and Personal Assistant
- **Modules:** Tasks, reminders, Markdown notes, daily briefing templates, optional OS calendar bridge.
- **Goals:** Provide fast offline personal organization integrated with memory and automation triggers.
- **Required Decisions:** Scope of external OS calendar sync (v1 vs v1.x).
- **Dependencies:** Phases 15, 19, 20.
- **Expected Deliverables:** Finalized [FEATURE_PRODUCTIVITY.md](../02_Feature_Documentation/FEATURE_PRODUCTIVITY.md) & integration notes.
- **Completion Criteria:** Reminder persistence across restarts and relative date resolution rules defined.

### Phase 17: Internet and Browser Intelligence
- **Modules:** Offline Lock policy, static HTTP readability fetch, optional search provider adapter, on-demand Playwright isolated profile, download staging.
- **Goals:** Enable optional web assistance while preserving offline core operation and web prompt-injection defense.
- **Required Decisions:** Search backend provider & Playwright profile policy.
- **Dependencies:** Phases 06, 14, 21.
- **Expected Deliverables:** Approved [INTERNET_BROWSER_AND_WEB_ENGINE.md](../14_Integrations_and_Plugins/INTERNET_BROWSER_AND_WEB_ENGINE.md).
- **Completion Criteria:** Offline fallback, anti-bot/CAPTCHA respect, and source citation rules specified.

### Phase 18: System Monitoring and Management
- **Modules:** CPU, 16 GB unified RAM/swap, SSD storage, battery/thermal monitors, process controls, Resource Governor signals.
- **Goals:** Protect laptop stability by feeding live memory pressure into model eviction and automation throttling.
- **Required Decisions:** Telemetry polling intervals & battery-saver auto-thresholds.
- **Dependencies:** Phases 07, 12.
- **Expected Deliverables:** Approved [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) & [FEATURE_SYSTEM_MONITORING.md](../02_Feature_Documentation/FEATURE_SYSTEM_MONITORING.md).
- **Completion Criteria:** Memory budget math and `MemoryWarn` eviction triggers validated.

### Phase 19: Memory and Knowledge System
- **Modules:** 4-tier memory hierarchy, rolling conversation compaction, fact provenance & conflict resolution, hybrid FTS5 + vector RAG, Incognito & deletion APIs.
- **Goals:** Deliver accurate local RAG and personalized context with complete user control.
- **Required Decisions:** `OQ-15` (Select and benchmark compact local embedding model).
- **Dependencies:** Phases 06, 14.
- **Expected Deliverables:** Approved [MEMORY_ARCHITECTURE.md](../08_Memory_and_Knowledge/MEMORY_ARCHITECTURE.md) & [KNOWLEDGE_RETRIEVAL_AND_INDEXING.md](../08_Memory_and_Knowledge/KNOWLEDGE_RETRIEVAL_AND_INDEXING.md).
- **Completion Criteria:** Chunking, RRF ranking, provenance, and complete deletion guarantees finalized.

### Phase 20: Database and Local Storage
- **Modules:** SQLite WAL schema, FTS5 virtual tables, `sqlite-vec` integration, schema migrations, OS Keychain secrets, optional SQLCipher evaluation.
- **Goals:** Replace legacy JSON storage with transactional, searchable, portable local persistence.
- **Required Decisions:** `OQ-08` (Approve SQLite + FTS5 + `sqlite-vec`), encryption-at-rest toggle.
- **Dependencies:** Phases 15, 16, 19, 21.
- **Expected Deliverables:** Approved [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md).
- **Completion Criteria:** All tables, indexes, migration strategy, and backup/wipe semantics defined.

---

## Related Documentation

- [DEVELOPMENT_ROADMAP.md](./DEVELOPMENT_ROADMAP.md) — Master 28-phase overview.
- [PHASES_01_TO_10_FOUNDATION_AI_VOICE.md](./PHASES_01_TO_10_FOUNDATION_AI_VOICE.md) — Previous 10 phases.
- [PHASES_21_TO_28_SECURITY_STACK_REVIEW.md](./PHASES_21_TO_28_SECURITY_STACK_REVIEW.md) — Final 8 phases.
