# Feature: Productivity

## 1. Overview
**Productivity** equips LUNA with local-first personal organization tools—tasks, reminders, quick notes, calendar-related assistance, daily planning, and contextual workflow suggestions—all stored privately on the user's machine with optional future integration to native OS calendars.

## 2. Purpose
To give users a fast, voice- and text-accessible personal assistant for capturing thoughts, managing tasks, and planning their day without forcing them into cloud productivity subscriptions.

## 3. Problem Statement
Capturing a reminder or note mid-work often requires opening a heavy app or browser, while cloud task managers lock personal plans behind external accounts and lack awareness of local files, automations, and active work context.

## 4. Goals
- Store tasks, notes, and reminders locally in structured ACID storage (SQLite) for instant offline access.
- Allow effortless voice/text capture (*"Remind me tomorrow at 9 AM to submit the report"*).
- Connect productivity items cleanly to [Automation Engine](./FEATURE_AUTOMATION_ENGINE.md) and [Memory and Knowledge](./FEATURE_MEMORY_AND_KNOWLEDGE.md).

## 5. Detailed Functionality
- **Task Management:** Create, prioritize, tag, schedule due dates, complete, and search to-do items and sub-tasks.
- **Reminders:** Time-based and recurring local reminders delivered via native desktop notifications and optional spoken alert.
- **Notes:** Rich Markdown notes indexed automatically into local FTS5 + semantic search so notes become searchable knowledge.
- **Calendar-Related Assistance:** Local schedule view and optional read/create integration with OS native calendars (e.g., macOS EventKit / `.ics` files, `PROPOSED` optional).
- **Daily Planning:** Morning/end-of-day briefings summarizing due tasks, upcoming reminders, and unfinished items.
- **Personal Workflow Assistance & Productivity Automation:** Link tasks/notes to LUNA workflows (e.g., *"Remind me when I haven't reviewed Downloads this week"*).
- **Contextual Suggestions:** Non-intrusive suggestions grounded in active tasks/notes (only when enabled by user).

## 6. User Experience
- **Quick Capture Bar:** Capture a note or reminder in < 1 second via voice or hotkey without losing window focus.
- **Today View:** Clean sidebar/panel showing `Today's Tasks`, `Upcoming Reminders`, and `Recent Notes`.

## 7. Voice Interaction
- *"Add a task: benchmark Parakeet vs Whisper on M5"*
- *"Remind me in 45 minutes to check the build"*
- *"What's on my list for today?"*

## 8. Text and Visual Interaction
- Markdown note editor with live preview, drag-and-drop task prioritization, due-date chips, and clickable links to referenced local files.

## 9. Internal Working Mechanism
1. Natural-language time/date expressions (*"next Monday at 3pm"*) are parsed deterministically (`dateparser` / local parser) and confirmed by LLM tool arguments.
2. Tasks, reminders, and notes persist in SQLite tables (`tasks`, `reminders`, `notes`) with FTS5 triggers for instant search.
3. Reminders register wake timers in the **Automation Engine** scheduler to fire native OS notifications.

## 10. Architecture
Uses **LUNA Core**, **Local Storage Infrastructure**, **Knowledge Retrieval Engine**, and **Automation Engine** (for reminder triggers). See [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md) and [PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md](../14_Integrations_and_Plugins/PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md).

## 11. Required Components
- Task & Reminder CRUD Service
- Natural-Language Date/Time Normalizer
- Markdown Note Store & Auto-Indexer
- Desktop Notification Dispatcher
- Optional OS Calendar Bridge (EventKit / ICS)

## 12. AI Models and Runtime
- Core CRUD, search, and notifications require **zero AI models**.
- `qwen3.5:9b` / `qwen3:8b` powers natural-language extraction (turning messy voice notes into structured tasks) and daily planning summaries.

## 13. Technologies and Libraries
- SQLite + FTS5 (`PROPOSED`), `dateparser` / `chrono` (`UNDECIDED`), native OS notifications via Tauri notification plugin / `osascript` / `notify-rust`.

## 14. Data Flow
`Voice/Text Input` → `NL Extraction + Date Parsing` → `SQLite Persistence` → `FTS5/Vector Index Update` → `Scheduler Timer (if reminder)` → `OS Notification`.

## 15. Permissions
- Desktop notification permission; optional OS Calendar permission (macOS TCC `NSCalendarsUsageDescription`) only if external calendar sync is enabled by user.

## 16. Security and Privacy
- Notes and tasks remain 100% local in SQLite; supports user-initiated export (Markdown/JSON) and full deletion.

## 17. Dependencies
- Depends on: [Memory and Knowledge](./FEATURE_MEMORY_AND_KNOWLEDGE.md), [Automation Engine](./FEATURE_AUTOMATION_ENGINE.md), [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md).

## 18. Error Handling
- Ambiguous date/time (*"this Friday"* when today is Friday) → ask brief clarification or state exact resolved ISO date in confirmation.
- Missed reminder while laptop asleep → fire missed-reminder summary on wake with original scheduled time.

## 19. Performance Requirements
- Task/note creation and search: < 50 ms.

## 20. Testing and Acceptance Criteria
- Unit tests for relative date resolution, recurring reminders, and sleep/wake missed-reminder handling.
- End-to-end test verifying spoken reminder creates SQLite row and triggers desktop notification at target time.

## 21. Limitations
- Cross-device sync (e.g., phone ↔ Mac) is out of scope for core local-only v1 unless user syncs `.ics`/Markdown folders externally or future optional sync is added.

## 22. Future Scope
- Pomodoro/focus session mode; bidirectional CalDAV / Apple Calendar / Google Calendar optional plugin (`FUTURE`).

## 23. Related Documentation
- [PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md](../14_Integrations_and_Plugins/PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md)
- [FEATURE_MEMORY_AND_KNOWLEDGE.md](./FEATURE_MEMORY_AND_KNOWLEDGE.md)
- [FEATURE_AUTOMATION_ENGINE.md](./FEATURE_AUTOMATION_ENGINE.md)
- [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md)

## 24. Decision Status
- Local-first tasks, reminders, notes, and daily planning: `PROPOSED` (Tier 2 priority)
- External OS calendar integration timing: `UNDECIDED`
