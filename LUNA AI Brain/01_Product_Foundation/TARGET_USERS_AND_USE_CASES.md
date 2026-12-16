# TARGET USERS AND USE CASES

> **Decision Status:** `PROPOSED` (Synthesized from Project Context & Feature Scope; Target Launch Persona `UNDECIDED`)

---

## 1. Primary Target User Segments

Because LUNA's final product identity is still `UNDECIDED`, target user segments span power users, developers, privacy-focused professionals, and everyday desktop multitaskers:

| Persona | Profile | Primary Pain Points | Key LUNA Capabilities |
|---|---|---|---|
| **1. Privacy-Conscious Power User** | Knowledge worker, researcher, or creator handling sensitive local documents | Refuses to upload private PDFs/notes/screens to cloud LLMs; tired of repetitive file & desktop chores | Local RAG knowledge base, offline voice/text assistant, PDF/file utilities, strict privacy controls |
| **2. Software Developer / Technical Builder** | Engineer working across terminal, IDE, docs, and local models | Context-switching between coding, system health, package updates, and debugging screen errors | `qwen2.5-coder:7b` routing, screen/error OCR, terminal/automation workflows, package & system monitoring |
| **3. Hands-Free / Voice-First Multitasker** | User who prefers speaking commands while working, reading, or managing media | Typing interrupts flow; existing OS voice assistants cannot chain real desktop tasks | Wake-word + push-to-talk, low-latency STT/TTS, barge-in, media control, reminders & quick actions |
| **4. Workflow Automator** | Operations, student, or productivity-focused user running recurring desktop tasks | Writing scripts/AppleScripts is tedious; Zapier/cloud tools cannot access local files securely | Natural-language automation creation, scheduled/event triggers, approval-gated multi-step flows |
| **5. PC / Desktop Gamer (`FUTURE` / Secondary)** | User switching between work and gaming sessions | Monitoring thermals/RAM, launching games, toggling focus/media modes without clutter | Gaming Hub library discovery, performance snapshots, media/volume voice control |

---

## 2. Representative End-to-End Use Cases

### Use Case 1: Offline Document Research & File Organization
- **Trigger (Voice or Text):** *"Find all tax invoices from 2025 in Downloads, extract the totals into a summary note, and move the PDFs into Documents/Taxes/2025."*
- **Subsystems Involved:** Voice Engine → AI Intelligence → File Management Engine → Knowledge Retrieval / Document Processing (PyMuPDF) → Security & Permission Engine (confirmation for file moves) → Memory Engine.
- **Verification:** LUNA previews the matched files and destination path, awaits user approval, performs moves, verifies destination file existence/counts, and creates the summary note citing exact filenames.

### Use Case 2: Screen-Aware Troubleshooting (Local Vision + Coding Model)
- **Trigger (Hotkey + Voice):** *"Look at this build error on my screen and explain why it's failing."*
- **Subsystems Involved:** Screen Tools / Vision Engine (`mss` + `glm-ocr:latest` or `qwen3-vl:4b`) → Model Runtime (swap/route to `qwen2.5-coder:7b` if needed under 16 GB budget) → AI Intelligence → Desktop UI / TTS.
- **Privacy Guard:** Sensitive regions or password managers are excluded or confirmed before capture.

### Use Case 3: Hands-Free Voice Control & Media/Productivity Flow
- **Trigger (Wake Word or PTT):** *"Pause Spotify, set a reminder at 5 PM to review the pull request, and tell me how much RAM is free."*
- **Subsystems Involved:** Voice Engine → Intent Recognition & Task Decomposition → Media Control Adapter + Productivity Engine + System Monitoring Engine → TTS Response.
- **Verification:** Confirms media state changed to `Paused`, reminder persisted in SQLite, and live RAM metric read from OS.

### Use Case 4: Scheduled Local Automation with Approval Gate
- **Trigger (Natural Language):** *"Every Friday at 6 PM, summarize my weekly notes folder, check for duplicate large files in Downloads, and ask me before moving anything to Trash."*
- **Subsystems Involved:** Automation Engine → Scheduler → Knowledge/File Engines → Notification & Approval UX → Audit Logger.
- **Safety:** Destructive deletion/trash step is paused until explicit user confirmation.

### Use Case 5: Optional Online Research (Without Mandatory Cloud AI)
- **Trigger (Text/Voice):** *"Search the web for the latest Sherpa-ONNX release notes and compare them with my cached voice models."*
- **Subsystems Involved:** AI Intelligence → Browser & Internet Engine (explicitly authorized web fetch) → Local Storage / Asset Inspector → Local LLM synthesis with source URLs.
- **Offline Graceful Failure:** If offline, LUNA explicitly states network is unavailable and offers to inspect local model caches instead.

---

## 3. Related Documentation

- [PRODUCT_VISION.md](./PRODUCT_VISION.md) — Core strategic vision.
- [PRODUCT_IDENTITY.md](./PRODUCT_IDENTITY.md) — How target personas map to Assistant vs Operating Layer.
- [COMPLETE_FEATURE_CATALOG.md](../02_Feature_Documentation/COMPLETE_FEATURE_CATALOG.md) — Full capability breakdown.
- [FEATURE_PRIORITIZATION.md](../02_Feature_Documentation/FEATURE_PRIORITIZATION.md) — Which use cases belong in MVP vs later phases.
- [END_TO_END_REQUEST_LIFECYCLES.md](../10_System_Architecture/END_TO_END_REQUEST_LIFECYCLES.md) — Sequence diagrams of these flows across subsystems.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Unresolved primary persona prioritization (`OQ-02`).
