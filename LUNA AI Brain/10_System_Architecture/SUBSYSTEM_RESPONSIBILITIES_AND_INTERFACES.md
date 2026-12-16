# SUBSYSTEM RESPONSIBILITIES AND INTERFACES

> **Decision Status:** `PROPOSED` (Subsystem Boundaries & Contracts)

---

## 1. All 16 Conceptual Subsystems

| # | Subsystem | Primary Responsibility | Key Inputs | Key Outputs | Detailed Architecture Doc |
|---|---|---|---|---|---|
| **1** | **Desktop Interface** | Visual presentation, command palette, chat, voice pill, approval modals, settings | User clicks/typing, state events from Core | Intent commands, approval tokens, settings updates | [DESKTOP_UX_AND_INTERACTION_MODES.md](../13_UI_UX/DESKTOP_UX_AND_INTERACTION_MODES.md) |
| **2** | **LUNA Core** | Central coordinator, session state, event bus, tool registry & dispatcher, cancellation | Inputs from UI/Voice/Automation | Dispatched tasks, streamed events, structured outcomes | [SYSTEM_ARCHITECTURE.md](./SYSTEM_ARCHITECTURE.md) |
| **3** | **AI Intelligence Engine** | NLU, intent triage, context assembly, model routing, multi-step planning, verification | Normalized requests, memory/RAG context | Tool proposals, streamed answers, honest failures | [AI_ARCHITECTURE.md](../03_AI_Intelligence/AI_ARCHITECTURE.md) |
| **4** | **Model Runtime Layer** | Load/unload local LLM/VLM/OCR weights, cap concurrency (1–2), abstract Ollama/llama.cpp/MLX | Model requests, RAM pressure signals | Token streams, embeddings, resident status | [MODEL_ROUTING_AND_ORCHESTRATION.md](../03_AI_Intelligence/MODEL_ROUTING_AND_ORCHESTRATION.md) |
| **5** | **Voice Engine** | Audio I/O, wake-word, PTT, noise reduction, VAD, local STT/TTS, barge-in | Mic PCM stream, TTS text chunks | Transcripts, spoken audio, mic state events | [VOICE_ARCHITECTURE.md](../04_Voice_Intelligence/VOICE_ARCHITECTURE.md) |
| **6** | **Vision Engine** | On-demand screen/window capture, Retina DPI mapping, OCR (`glm-ocr`), VQA (`qwen3-vl`), privacy blocklist | Capture/OCR requests | Extracted text, answers, UI bounding boxes | [VISION_ARCHITECTURE.md](../05_Vision_System/VISION_ARCHITECTURE.md) |
| **7** | **Memory Engine** | Working context, conversation threads, rolling compaction, long-term fact store & deletion | Chat turns, explicit remember/forget | Assembled context, memory CRUD responses | [MEMORY_ARCHITECTURE.md](../08_Memory_and_Knowledge/MEMORY_ARCHITECTURE.md) |
| **8** | **Knowledge Retrieval Engine** | Folder scanning, chunking, FTS5 + vector indexing, hybrid RRF search | Authorized folders, search queries | Ranked citation-tagged chunks | [KNOWLEDGE_RETRIEVAL_AND_INDEXING.md](../08_Memory_and_Knowledge/KNOWLEDGE_RETRIEVAL_AND_INDEXING.md) |
| **9** | **Computer Control Engine** | Native OS APIs, AX tree, window/app management, media control, safe input fallback | Authorized control tool calls | Verified OS state outcomes | [COMPUTER_CONTROL_ARCHITECTURE.md](../06_Computer_Control/COMPUTER_CONTROL_ARCHITECTURE.md) |
| **10** | **Automation Engine** | NL-to-workflow compilation, schedules, file/OS triggers, DAG runner, retries | Workflow specs, trigger events | Background tool calls, approval requests, run logs | [AUTOMATION_ARCHITECTURE.md](../07_Automation_Engine/AUTOMATION_ARCHITECTURE.md) |
| **11** | **File Management Engine** | Safe search/move/copy/trash, undo journal, duplicate hashing, PDF/DOCX extraction | Authorized file tool calls | Dry-run plans, extracted text, verified outcomes | [FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md](../07_Automation_Engine/FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md) |
| **12** | **Browser & Internet Engine** | Optional web search, clean HTTP fetch, Playwright automation, gated downloads | Authorized online tool calls | Cited web snippets, downloaded files, offline errors | [INTERNET_BROWSER_AND_WEB_ENGINE.md](../14_Integrations_and_Plugins/INTERNET_BROWSER_AND_WEB_ENGINE.md) |
| **13** | **System Monitoring Engine** | CPU, 16 GB unified RAM/swap, storage, battery, process telemetry & resource alerts | OS kernel/process metrics | Live metrics, `MemoryWarn`/`LowBattery` events | [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) |
| **14** | **Security & Permission Engine** | Policy evaluation, risk tiers, path/domain guards, user approval tokens, audit log | Every tool call & plugin request | Allow / RequireApproval / Deny + audit records | [SECURITY_ARCHITECTURE.md](../09_Security_and_Privacy/SECURITY_ARCHITECTURE.md) |
| **15** | **Plugin & Tool Engine** | Manifest discovery, capability consent, sandboxed subprocess IPC, crash isolation | Plugin manifests, tool calls | Validated plugin outputs or contained errors | [PLUGIN_AND_EXTENSION_ARCHITECTURE.md](../14_Integrations_and_Plugins/PLUGIN_AND_EXTENSION_ARCHITECTURE.md) |
| **16** | **Local Storage Infrastructure** | SQLite WAL DB, FTS5, `sqlite-vec`, migrations, OS Keychain secrets | Structured read/write queries | Transactional persistence, backups, wipes | [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md) |

---

## 2. Inter-Subsystem Communication Rules (`PROPOSED`)

- **UI ↔ LUNA Core:** Typed async request/response commands + event stream (status, token deltas, mic/capture indicators, approval requests).
- **LUNA Core ↔ Subsystems:** In-process async calls (or local loopback IPC if Python sidecar + Rust host split is chosen per `OQ-06`).
- **LUNA Core ↔ Plugins:** Strict out-of-process JSON-RPC/MCP IPC with timeouts—never shared memory.
- **Error Propagation Contract:** Errors never cross subsystem boundaries as raw stack traces; each error carries `{code, subsystem, recoverable, user_message, technical_detail}`.

---

## 3. Related Documentation

- [SYSTEM_ARCHITECTURE.md](./SYSTEM_ARCHITECTURE.md) — Visual diagram and layers.
- [END_TO_END_REQUEST_LIFECYCLES.md](./END_TO_END_REQUEST_LIFECYCLES.md) — Concrete runtime call sequences.
- [TECHNOLOGY_STACK_EVALUATION.md](../11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md) — Language/IPC choices (`OQ-05`, `OQ-06`).
