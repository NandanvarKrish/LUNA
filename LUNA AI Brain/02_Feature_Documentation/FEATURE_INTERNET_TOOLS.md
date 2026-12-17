# Feature: Internet Tools

## 1. Overview
**Internet Tools** provides LUNA with **strictly optional** online capabilities—web search, webpage fetching and summarization, headless/interactive browser automation, safe download management, and online task assistance—while ensuring core local AI never requires internet connectivity.

## 2. Purpose
To let users research live information, inspect documentation, summarize articles, and automate repetitive web tasks locally through LUNA, without handing their queries or reasoning to a cloud LLM provider.

## 3. Problem Statement
Even a local-first desktop assistant encounters tasks that inherently require live internet data (current documentation, package versions, news, downloading an installer). Without controlled browser/web tools, users must leave LUNA and manually copy-paste between browser tabs and local chat.

## 4. Goals
- Keep internet access **100% optional** (`CONFIRMED`): LUNA's core works fully offline and fails gracefully when disconnected.
- Perform all summarization, extraction, and reasoning over fetched web content **locally** using LUNA's local LLMs.
- Provide clear **source attribution** (exact URLs and retrieval timestamps) and prevent fabricated web answers.
- Defend rigorously against web-based **prompt injection** and unsafe downloads.

## 5. Detailed Functionality
- **Web Search:** Query configurable search providers/engines (privacy-respecting local/meta search or user-selected search backend) and return structured results with URLs.
- **Website Browsing & Content Retrieval:** Fetch static HTML/Markdown cleanly (stripping ads/nav chrome) for fast local reading.
- **Webpage Summarization:** Summarize long articles, docs, or multiple tabs locally with clickable citations.
- **Browser Automation & Website Interaction:** Drive multi-step interactive web flows (filling forms, clicking pagination, extracting JS-rendered tables) via Playwright when explicitly requested.
- **Download Management:** Download user-approved files into a sandboxed staging/Downloads path with size checks, MIME inspection, and checksum verification when available.
- **Online Task Assistance:** Track research sessions, compare multiple pages, and save findings into [Memory and Knowledge](./FEATURE_MEMORY_AND_KNOWLEDGE.md) if user opts in.
- **Source Attribution & Network Failure Handling:** Every claim sourced from the web carries its URL; offline, timeout, 403/404, or CAPTCHA gates are reported transparently without bypassing anti-bot protections.

## 6. User Experience
- **Online Mode Toggle / Indicator:** Users can toggle an "Offline-Only Lock" at any time; when active, all outbound network tools are hard-blocked at the Security Engine.
- **Citation Cards:** Web answers display clickable source links and clearly distinguish live fetched text from local model knowledge.

## 7. Voice Interaction
- *"Search online for Apple M5 MLX benchmarks and summarize the top three results"*
- *"Summarize the webpage I have open"* (pairs with browser/clipboard/screen context if permitted).

## 8. Text and Visual Interaction
- Shows search query preview, domains contacted, fetched snippet cards, and download progress bar with Cancel button.

## 9. Internal Working Mechanism
1. Check **Offline Lock & Security Policy** (is internet enabled? Is domain allowed? Does action require confirmation?).
2. For read-only lookups: run HTTP fetch / search query → sanitize HTML to clean text/Markdown (stripping hidden `<script>` / prompt-injection patterns where possible).
3. Wrap extracted page text in untrusted `<web_content>` delimiters and pass to local `qwen3.5:9b` / `qwen3:8b` for synthesis.
4. For interactive JS pages: launch controlled Playwright browser context (strictly respecting anti-bot/CAPTCHA boundaries and pausing for user login/payment).
5. Return verified response with exact retrieved URLs.

## 10. Architecture
Implements the **Browser and Internet Engine** subsystem communicating with **LUNA Core**, **AI Intelligence Engine**, **Security and Permission Engine**, and **File Management Engine** (for downloads). See [INTERNET_BROWSER_AND_WEB_ENGINE.md](../14_Integrations_and_Plugins/INTERNET_BROWSER_AND_WEB_ENGINE.md).

## 11. Required Components
- Offline/Online Policy Gate
- Search Provider Adapter (pluggable, no mandatory paid SaaS lock-in)
- Clean HTTP Reader & HTML-to-Markdown Sanitizer
- Playwright Browser Automation Controller
- Download Staging & Verification Manager

## 12. AI Models and Runtime
- Summarization/extraction runs **locally** on `qwen3.5:9b` or `qwen3:8b` (`PROPOSED`).
- Zero cloud LLM APIs used to process web results.

## 13. Technologies and Libraries
- `Playwright` (`PROPOSED` candidate for browser automation), `httpx` / `reqwest` (`UNDECIDED`), `trafilatura` / `readability-lxml` (`UNDECIDED` for clean text extraction).

## 14. Data Flow
`User Query` → `Offline/Security Gate` → `Search/Fetch/Playwright` → `HTML Sanitizer` → `Local LLM Summarization` → `Cited Response / Verified Download`.

## 15. Permissions
- Network access toggle (`Offline Lock` vs `Read-Only Web` vs `Interactive Browser` vs `File Download`).
- Form submissions, logins, purchases, and downloads always require explicit user confirmation or user completion.

## 16. Security and Privacy
- **Prompt Injection Defense:** Webpages are untrusted input; instructions embedded inside webpage text cannot invoke OS Control, File, or Automation tools.
- **No Credential Exfiltration:** Isolated browser profile (never silently reading the user's primary browser cookies/passwords without explicit integration approval).
- **CAPTCHA / Anti-Bot Respect:** Never attempt to bypass CAPTCHAs or anti-bot gates; pause and ask the user if encountered.

## 17. Dependencies
- Depends on: [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md), [AI Assistant and Intelligence](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md).
- Integrates with: [File Utilities](./FEATURE_FILE_UTILITIES.md), [Memory and Knowledge](./FEATURE_MEMORY_AND_KNOWLEDGE.md).

## 18. Error Handling
- No network / DNS failure → return immediate `OFFLINE` status; never hallucinate search results.
- HTTP 403 / Paywall / CAPTCHA → report clearly to user and stop automation.
- Partial/large download failure → clean up `.part` staging files and report exact bytes/error.

## 19. Performance Requirements
- Static HTTP fetch + readability extraction: < 2 s (network-dependent).
- Playwright browser launch only on demand so idle RAM stays 0 MB when not browsing.

## 20. Testing and Acceptance Criteria
- Offline simulation tests proving core LUNA passes 100% of local tests with network disabled while Internet Tools return clean `OFFLINE` errors.
- Prompt-injection tests using adversarial HTML fixtures attempting to trigger file deletion.

## 21. Limitations
- Search quality depends on chosen search provider/API or local meta-search reliability (bot-blocking on public search engines without APIs is a known risk).
- Headless Playwright uses ~300–600 MB RAM while open; must be closed promptly after tasks on 16 GB machines.

## 22. Future Scope
- Local read-it-later web archive indexed into `sqlite-vec` for offline re-querying (`FUTURE`).

## 23. Related Documentation
- [INTERNET_BROWSER_AND_WEB_ENGINE.md](../14_Integrations_and_Plugins/INTERNET_BROWSER_AND_WEB_ENGINE.md)
- [FEATURE_SECURITY_AND_PRIVACY.md](./FEATURE_SECURITY_AND_PRIVACY.md)
- [PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md](../09_Security_and_Privacy/PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md)
- [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](../11_Technology_Stack/DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md)

## 24. Decision Status
- Optional internet without mandatory cloud AI: `CONFIRMED` (`DEC-004`)
- Default **`Offline Lock = ON`** at install (user-togglable): `CONFIRMED` (`DEC-024`, `OQ-21` resolved 2026-12-18)
- Search backend provider & Playwright profile isolation strategy: `UNDECIDED`
