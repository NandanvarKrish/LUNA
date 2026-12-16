# FILE SYSTEM AND DOCUMENT PROCESSING

> **Decision Status:** `PROPOSED` (Safe File Engine & Document Pipeline) | `UNDECIDED` (Exact Libraries: PyMuPDF vs Rust/Python Mix)

---

## 1. Subsystem Overview

The **File Management Engine** implements safe file operations, multi-stage duplicate detection, metadata extraction, format conversion, and document parsing (PDF, DOCX, Markdown, CSV, TXT) for both direct user requests and [Knowledge Retrieval](../08_Memory_and_Knowledge/KNOWLEDGE_RETRIEVAL_AND_INDEXING.md).

---

## 2. Safety Architecture for File Mutations

1. **Path Canonicalization & Containment:** Every path is resolved (`realpath`) and verified to sit strictly inside a user-authorized root (`~/Documents`, `~/Downloads`, etc.) and outside immutable deny-lists (`/System`, `~/.ssh`, `~/.gnupg`, LUNA policy DB).
2. **Dry-Run Preview First:** Any batch rename, move, copy, or organize command produces a deterministic preview list (`old_path`, `new_path`, `collision_status`) before executing.
3. **Collision Protection:** Never silently overwrite existing files; require explicit conflict policy (`skip`, `rename_with_suffix`, `confirm_overwrite`).
4. **Trash-First Deletion:** Deletions call OS Trash (`send2trash` / native `NSFileManager trashItemAtURL`) by default. Permanent `unlink` is disabled for bulk runs and gated behind `T3` confirmation.
5. **Undo Journal:** Every move/rename logs `(op_id, timestamp, src_path, dst_path)` in SQLite so recent actions can be rolled back cleanly.

---

## 3. Document Processing Pipeline

| Format | Candidate Parser (`UNDECIDED`) | Extracted Outputs | Scanned / Image Fallback |
|---|---|---|---|
| **PDF** | `PyMuPDF` (`fitz`) | Text per page, outline/TOC, page count, embedded metadata, split/merge | If page text length ≈ 0, render page image → `glm-ocr:latest` |
| **DOCX** | `python-docx` | Paragraphs, headings, tables, core properties | N/A |
| **Markdown / Text / Code / CSV** | Native UTF-8 streaming reader | Line-numbered sections, CSV headers/row stats | N/A |
| **Images (PNG/JPG/WebP)** | `Pillow` + EXIF reader | Dimensions, EXIF metadata, OCR via `glm-ocr:latest` or VQA via `qwen3-vl:4b` | Native |

---

## 4. Duplicate Detection Algorithm

To scan gigabytes quickly without reading every file unnecessarily:
1. Group files by exact byte size (`st_size`); discard unique sizes immediately.
2. For size-matched groups, compute fast partial hash (first 4 KB + middle 4 KB + last 4 KB).
3. Only for partial-hash matches, compute full **SHA-256** digest to confirm true byte-for-byte duplicates.
4. Present duplicate groups sorted by reclaimable space; default action is preview + move selected copies to Trash.

---

## 5. Related Documentation

- [FEATURE_FILE_UTILITIES.md](../02_Feature_Documentation/FEATURE_FILE_UTILITIES.md) — Full 24-section feature specification.
- [KNOWLEDGE_RETRIEVAL_AND_INDEXING.md](../08_Memory_and_Knowledge/KNOWLEDGE_RETRIEVAL_AND_INDEXING.md) — How extracted document text feeds local RAG.
- [SCREEN_CAPTURE_OCR_AND_VISUAL_GROUNDING.md](../05_Vision_System/SCREEN_CAPTURE_OCR_AND_VISUAL_GROUNDING.md) — Scanned PDF OCR path using `glm-ocr:latest`.
- [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](../11_Technology_Stack/DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md) — Evaluation of `PyMuPDF` and `python-docx`.
