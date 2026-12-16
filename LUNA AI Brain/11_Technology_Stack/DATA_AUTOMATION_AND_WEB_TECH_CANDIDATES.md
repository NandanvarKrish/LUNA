# DATA, AUTOMATION, AND WEB TECH CANDIDATES

> **Decision Status:** `UNDECIDED` (`OQ-08` & Library Selections) | `LEGACY` (Flat JSON Storage Rejected)  
> **Supports Subsystems:** `6. Vision`, `8. Knowledge Retrieval`, `9. Computer Control`, `11. File Management`, `12. Browser & Internet`, `16. Local Storage`

---

## 1. Memory & Local Storage Candidates

| Candidate | Role | Advantages | Disadvantages | Alternatives | Recommendation & Status |
|---|---|---|---|---|---|
| **SQLite + FTS5** | Relational DB + BM25 full-text search | Zero-daemon single file, ACID + WAL, built-in FTS5, tiny RAM (~5–20 MB) | Write concurrency requires WAL & single-writer discipline | DuckDB, Postgres | `PROPOSED` primary local DB / `UNDECIDED` (`OQ-08`) |
| **`sqlite-vec`** | Local vector similarity inside SQLite | Single-file hybrid SQL + FTS5 + vectors; atomic deletion across tables; C extension | Brute-force KNN scales well to ~100k chunks, slower at millions | LanceDB, Qdrant local, Chroma | `PROPOSED` local vector store / `UNDECIDED` (`OQ-08`) |
| **JSON files (`LEGACY`)** | Flat-file storage used in LUNA v1 | Human-readable | No transactions, no FTS/vectors, high RAM on large logs | SQLite | `LEGACY` — **Rejected** for core storage |

---

## 2. Screen, Vision & Browser Candidates

| Candidate | Role | Advantages | Disadvantages | Alternatives | Recommendation & Status |
|---|---|---|---|---|---|
| **`mss`** | Cross-platform screen capture | Very fast, pure Python/C-types, multi-monitor aware | On macOS/Wayland, still subject to OS capture permissions & doesn't natively exclude LUNA overlay | `ScreenCaptureKit` (macOS), `screenshots` crate (Rust) | `PROPOSED` cross-platform + `ScreenCaptureKit` on macOS / `UNDECIDED` |
| **`OpenCV`** (`opencv-python-headless`) | Image resize, crop, contrast, diffing | Fast C++ image ops, perceptual diff checks for action verification | Large wheel (~50–90 MB) if only basic resize/crop is needed | `Pillow` + `NumPy` (lighter) | Evaluate `Pillow` first for simple ops; `OpenCV` if advanced UI diffing needed / `UNDECIDED` |
| **`Playwright`** | Interactive browser automation | Reliable cross-browser engine (Chromium/WebKit), auto-waits, isolated contexts | Downloads browser binary (~250+ MB) & uses ~300–600 MB RAM when active | `httpx` + `trafilatura` (static read), Chrome DevTools | `httpx` for read-only web + **Playwright on demand** for interactive tasks / `UNDECIDED` |

---

## 3. Document Processing & OS Fallback Candidates

| Candidate | Role | Advantages | Disadvantages | Alternatives | Recommendation & Status |
|---|---|---|---|---|---|
| **`PyMuPDF` (`fitz`)** | PDF text/metadata/page rendering | Extremely fast C library (MuPDF), extracts layout/TOC and renders scanned pages for `glm-ocr` | AGPL/commercial licensing must be checked against LUNA's MIT license! | `pypdf` + `pdfplumber` + `pdfium` (Apache/BSD) | **License check required** (`AGPL` vs `MIT` compatibility!) before approving / `UNDECIDED` |
| **`python-docx`** | `.docx` reading & creation | Standard, lightweight, offline MIT-licensed DOCX parser | Does not read legacy binary `.doc` files | `mammoth`, `pandoc` | `PROPOSED` candidate / `UNDECIDED` |
| **`PyAutoGUI`** | Cross-platform mouse/keyboard fallback | Simple fallback API across macOS/Win/Linux | Fails on Wayland, fragile on Retina scaling without DPI math, secondary to Accessibility APIs | Native `CGEvent` / `SendInput` / `enigo` (Rust) | Strict **Tier 3 fallback only** / `UNDECIDED` |

> **Important Legal/Engineering Catch (`VERIFIED` Observation to Track):** `PyMuPDF` uses MuPDF under AGPLv3 (commercial license required for closed/non-AGPL distribution). Because LUNA's repo currently uses the **MIT License**, the owner should review AGPL compatibility (`pypdfium2` / `pdfplumber` as permissive alternatives) before locking in `PyMuPDF`!

---

## 4. Related Documentation

- [TECHNOLOGY_STACK_EVALUATION.md](./TECHNOLOGY_STACK_EVALUATION.md) — Master stack summary.
- [LOCAL_STORAGE_AND_DATABASE_SCHEMA.md](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md) — SQLite schema design.
- [FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md](../07_Automation_Engine/FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md) — Document extraction pipeline.
- [INTERNET_BROWSER_AND_WEB_ENGINE.md](../14_Integrations_and_Plugins/INTERNET_BROWSER_AND_WEB_ENGINE.md) — Playwright isolation & static fetch.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-08`.
