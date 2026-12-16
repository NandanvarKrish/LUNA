# SCREEN CAPTURE, OCR, AND VISUAL GROUNDING

> **Decision Status:** `PROPOSED` (Pipeline Mechanics) | `UNDECIDED` (Capture Backend & Coordinate Grounding Benchmarks)

---

## 1. Screen Capture & Retina DPI Handling

On macOS Retina displays (like Apple M5 MacBook Air) and Windows HiDPI monitors, physical pixel coordinates differ from logical desktop coordinates (typically 2x scaling factor):

- **Capture Backends (`UNDECIDED`):**
  - `mss` (Python): Fast cross-platform framebuffer capture returning physical pixels per monitor.
  - `ScreenCaptureKit` (macOS native): Supports excluding specific windows/apps cleanly at the OS compositor level (including excluding LUNA's own overlay!).
- **Coordinate Normalization Rule (`PROPOSED`):** Every captured frame attaches a `CaptureMetadata` struct `{display_id, origin_x, origin_y, logical_width, logical_height, scale_factor}` so any bounding box returned by `qwen3-vl:4b` or OCR is deterministically mapped back to OS logical coordinates before preview or click dispatch.

---

## 2. OCR vs Visual Question Answering (VQA)

| Capability | Candidate Engine | Size | Best Used For | Strengths & Caveats |
|---|---|---:|---|---|
| **Specialized OCR** | `glm-ocr:latest` | 2.7 GB | Terminal stack traces, scanned PDFs, receipts, code screenshots, dense text | Compact, text-focused; preserves layout better than general chat LLMs |
| **Multimodal VQA & UI Grounding** | `qwen3-vl:4b` | 3.3 GB | Explaining charts/diagrams, describing UI state, locating icons/buttons without text | Understands layout & visuals; small 4B model benefits from cropped window captures rather than tiny icons across 4K full-screen |
| **Native OS OCR (`FUTURE` option)** | Apple Vision (`VNRecognizeTextRequest`) | ~0 GB extra | Ultra-fast zero-VRAM text extraction on macOS | Worth evaluating if `glm-ocr` is swapped out under RAM pressure |

---

## 3. Visual Grounding Strategy for Computer Control

When [Computer Control](../06_Computer_Control/COMPUTER_CONTROL_ARCHITECTURE.md) cannot locate a UI element via Accessibility trees (`AXUIElement` / UIA / AT-SPI):
1. Capture **only the target window** (not full multi-monitor desktop) to maximize pixel resolution per UI widget.
2. Prompt `qwen3-vl:4b` to return normalized `[ymin, xmin, ymax, xmax]` (0–1000 scale) + confidence label.
3. Convert normalized coordinates → window physical pixels → OS logical points.
4. Highlight target bounding box in LUNA's overlay for user confirmation (for risky clicks) and run post-click verification.

---

## 4. Related Documentation

- [VISION_ARCHITECTURE.md](./VISION_ARCHITECTURE.md) — Subsystem overview & privacy rules.
- [FEATURE_SCREEN_TOOLS_AND_VISION.md](../02_Feature_Documentation/FEATURE_SCREEN_TOOLS_AND_VISION.md) — Feature specification.
- [FEATURE_FILE_UTILITIES.md](../02_Feature_Documentation/FEATURE_FILE_UTILITIES.md) — Scanned PDF OCR fallback.
- [COMPUTER_CONTROL_ARCHITECTURE.md](../06_Computer_Control/COMPUTER_CONTROL_ARCHITECTURE.md) — Tier 3 visual fallback integration.
- [MODEL_BENCHMARKING_AND_EVALUATION.md](../12_Local_Infrastructure/MODEL_BENCHMARKING_AND_EVALUATION.md) — OCR & VQA benchmark criteria.
