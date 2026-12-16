# INTERNET, BROWSER, AND WEB ENGINE

> **Decision Status:** `CONFIRMED` (Strictly Optional; Never Required for Core Local AI) | `PROPOSED` (Isolation & Sanitization Design) | `UNDECIDED` (Search Provider & Playwright Profile Strategy)

---

## 1. Subsystem Overview

The **Browser and Internet Engine** powers [Internet Tools](../02_Feature_Documentation/FEATURE_INTERNET_TOOLS.md): optional web search, clean article retrieval, local webpage summarization, interactive Playwright browser automation, and user-approved downloads—while keeping LUNA's core 100% functional offline.

---

## 2. Two-Tier Retrieval Design (`PROPOSED`)

| Mode | Engine Candidate | RAM Footprint | When Used |
|---|---|---|---|
| **Lightweight Static Fetch** | `httpx` / `reqwest` + HTML-to-Markdown sanitizer (`trafilatura`) | ~10–30 MB | Reading docs, blog posts, static search/API endpoints |
| **Interactive Browser Automation** | `Playwright` (launched strictly on demand, closed after idle) | ~300–600 MB while open | JS-rendered SPAs, multi-page forms, dynamic tables |

On a **16 GB Apple M5**, closing idle Playwright browser contexts promptly after task completion prevents stealing memory from local LLMs/TTS.

---

## 3. Security, Privacy & Anti-Bot Rules

1. **Offline Lock Gate:** A single boolean lock in Security Engine blocks *every* outbound socket/Playwright launch when enabled.
2. **Isolated Browser Profile:** Playwright runs in a dedicated LUNA profile—never accessing the user's primary Safari/Chrome logins, saved passwords, or cookies unless explicitly imported/authorized.
3. **Web Prompt Injection Defense:** Fetched HTML/DOM text is stripped of hidden elements/scripts and tagged `<web_content trust="untrusted">` before entering local `qwen3.5:9b` / `qwen3:8b`.
4. **Strict Anti-Bot & Payment Boundaries:** LUNA must **never** attempt to bypass CAPTCHAs, Cloudflare/anti-bot gates, or complete payments/logins silently; when encountered, pause and hand control to the user or abort cleanly.
5. **Verified Source Attribution:** Every summarized claim retains exact source URLs and retrieval timestamps.

---

## 4. Related Documentation

- [FEATURE_INTERNET_TOOLS.md](../02_Feature_Documentation/FEATURE_INTERNET_TOOLS.md) — Full 24-section feature specification.
- [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](../11_Technology_Stack/DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md) — Playwright evaluation.
- [PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md](../09_Security_and_Privacy/PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md) — Web prompt-injection threat mitigations.
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md) — Managing browser RAM alongside local models.
