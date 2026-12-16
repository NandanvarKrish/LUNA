# Feature: File Utilities

## 1. Overview
**File Utilities** provides fast, safe, local file-system operations and document intelligence—covering searching, reading, organizing, renaming, moving, copying, trash-safe deletion, duplicate detection, metadata extraction, format conversion, and PDF/Office document processing.

## 2. Purpose
To eliminate tedious manual file wrangling and unlock the contents of local PDFs, documents, and folders via natural language and voice—without uploading private files to the cloud.

## 3. Problem Statement
Users accumulate cluttered `Downloads` and `Documents` folders, struggle to find files by content rather than exact filenames, and manually inspect dozens of PDFs/DOCX files to extract text, totals, or metadata.

## 4. Goals
- Perform all file search, organization, and document extraction 100% locally and offline.
- Enforce **safe file operations** (dry-run previews, collision checks, move-to-Trash default instead of irreversible `rm`).
- Support both filename/metadata search and content/PDF extraction cleanly.

## 5. Detailed Functionality
- **File & Folder Searching:** Fast search by glob/name, extension, size, modified date, and optional indexed content via [Memory and Knowledge](./FEATURE_MEMORY_AND_KNOWLEDGE.md).
- **File Organization & Batch Operations:** Group or sort directories by type, date, project, or extracted topic using a previewable plan before mutating anything.
- **File Reading, Creation, Renaming, Moving, Copying:** Atomic/safe primitives with overwrite protection and undo metadata (source → destination log).
- **Safe File Deletion:** Default to OS Trash/Recycle Bin; permanent deletion requires elevated explicit confirmation and never runs in bulk silently.
- **Document Processing & PDF Operations:** Extract text, page ranges, tables, outlines; split/merge PDFs; handle `.docx`, `.txt`, `.md`, `.csv`, `.json`.
- **Text Extraction (Scanned Docs):** Route image-only PDFs or scans to `glm-ocr:latest` via [Screen Tools and Visual Intelligence](./FEATURE_SCREEN_TOOLS_AND_VISION.md) when embedded text is absent.
- **File Conversion:** Local format conversions (e.g., Markdown ↔ DOCX/HTML/PDF, image format conversions) using deterministic local libraries.
- **Metadata Extraction:** Read EXIF, PDF author/page count, file hashes (SHA-256), and size statistics.
- **Duplicate Detection:** Multi-stage deduplication (file size grouping → partial hash → full SHA-256 hash) to avoid scanning every byte unnecessarily.

## 6. User Experience
- Batch operations always show a **Dry-Run Diff Table** (`Current Path` → `Proposed Path`, conflict warnings, total file count) with one-click Approve/Cancel.
- Recent file moves keep an **Undo** option when reversible.

## 7. Voice Interaction
- *"Find the largest duplicate files in my Downloads folder"*
- *"Extract pages 1 to 3 of contract.pdf and summarize the key dates"*
- *"Move all screenshots from Desktop into Pictures/Screenshots"* (triggers spoken/visual confirmation summary before move).

## 8. Text and Visual Interaction
- Interactive file cards with quick reveal-in-Finder/Explorer, preview drawer, and batch-rename regex/pattern previews.

## 9. Internal Working Mechanism
1. Path inputs pass through **Path Canonicalizer** (resolving symlinks and `..` traversal) and **Security Scope Validator** (checking user-authorized roots and blocklists like `/System`, `~/.ssh`).
2. Read-only queries run immediately within authorized directories.
3. Mutations build a **Mutation Plan** (checking destination collisions, disk space, and permissions).
4. After user approval, mutations execute sequentially, recording an undo journal in SQLite and verifying destination checksums/existence before confirming completion.

## 10. Architecture
Implements the **File Management Engine** interacting with **Security and Permission Engine**, **Knowledge Retrieval Engine** (indexing updates), **Vision Engine** (OCR fallback), and **Local Storage Infrastructure**. See [FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md](../07_Automation_Engine/FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md).

## 11. Required Components
- Path Canonicalizer & Scope Guard
- Fast Directory Walker & Metadata Scanner
- Multi-Stage Duplicate Hasher
- Document Parser Suite (PDF, DOCX, plain text/CSV/Markdown)
- Safe Mutation Planner & Undo Journal
- OS Trash Integration

## 12. AI Models and Runtime
- Deterministic file operations require **zero AI models**.
- `qwen3.5:9b` / `qwen3:8b`: semantic categorization suggestions, document summarization, smart naming proposals.
- `glm-ocr:latest` (2.7 GB): OCR fallback for scanned PDFs with no selectable text layer.

## 13. Technologies and Libraries
- PDF: `PyMuPDF` (`fitz`) (`PROPOSED` candidate).
- Word docs: `python-docx` (`PROPOSED` candidate).
- Trash: `send2trash` (Python) or `trash` crate (Rust) (`UNDECIDED`).
- Fast search: `ripgrep` / `ignore` crate / Spotlight `mdfind` (macOS) (`UNDECIDED`).

## 14. Data Flow
`User Request` → `Path & Scope Check` → `Scan / Parse Document` → `(Optional) Local LLM / OCR` → `Dry-Run Plan` → `Approval` → `Atomic Move/Write/Trash` → `Verify Path + Log Undo Journal`.

## 15. Permissions
- Scoped workspace/folder allowlists (e.g., `~/Documents`, `~/Downloads`, `~/Desktop`, user-added folders).
- Protected system/credential directories (`/System`, `/Library`, `~/.ssh`, `~/.gnupg`, app keychains) blocked by default.
- macOS TCC folder access / Full Disk Access considerations handled transparently.

## 16. Security and Privacy
- Path traversal (`../../`) and symlink escape prevention.
- File content read into LLM prompts is treated as untrusted data (defending against prompt injection hidden inside downloaded PDFs/DOCX).
- Zero cloud upload of documents.

## 17. Dependencies
- Depends on: [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md), [Local Storage](../08_Memory_and_Knowledge/LOCAL_STORAGE_AND_DATABASE_SCHEMA.md).
- Supports: [Automation Engine](./FEATURE_AUTOMATION_ENGINE.md), [Memory and Knowledge](./FEATURE_MEMORY_AND_KNOWLEDGE.md), [Screen Tools and Visual Intelligence](./FEATURE_SCREEN_TOOLS_AND_VISION.md).

## 18. Error Handling
- Destination already exists → never overwrite silently; prompt rename/skip/replace.
- File locked by another app or insufficient disk space → abort cleanly and restore/leave source untouched.
- Corrupted or password-protected PDF → report exact issue clearly; never fabricate extracted text.

## 19. Performance Requirements
- Metadata scan of 10,000 files: < 2 seconds on SSD.
- Duplicate detection uses size-bucketing first so non-matching files are never hashed.
- Streaming PDF page extraction to keep RAM footprint bounded on large documents.

## 20. Testing and Acceptance Criteria
- Unit tests for path traversal rejection, symlink containment, collision handling, and undo journal rollback.
- Integration tests on sample PDFs (text + scanned), DOCX, and multi-file duplicate sets.

## 21. Limitations
- Encrypted/DRM PDFs cannot be extracted without user-provided passwords.
- Conversion fidelity (e.g., complex DOCX layouts to PDF) depends on installed local converters.

## 22. Future Scope
- Real-time smart folders & automatic tagging; local audio/video file transcription utilities (`FUTURE`).

## 23. Related Documentation
- [FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md](../07_Automation_Engine/FILE_SYSTEM_AND_DOCUMENT_PROCESSING.md)
- [FEATURE_MEMORY_AND_KNOWLEDGE.md](./FEATURE_MEMORY_AND_KNOWLEDGE.md)
- [FEATURE_SECURITY_AND_PRIVACY.md](./FEATURE_SECURITY_AND_PRIVACY.md)
- [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](../11_Technology_Stack/DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md)

## 24. Decision Status
- Core capabilities & safe-by-default file rules: `PROPOSED`
- Library stack (`PyMuPDF`, `python-docx`, search backend): `UNDECIDED` (candidates evaluated)
