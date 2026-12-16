# VISION ARCHITECTURE

> **Decision Status:** `PROPOSED` (Subsystem Architecture & Ephemeral Privacy Model) | `UNDECIDED` (Capture Library & Default Privacy Blocklist, `OQ-18`)

---

## 1. Subsystem Overview

The **Vision Engine** handles local screen capture, image pre-processing, Optical Character Recognition (OCR), Visual Question Answering (VQA), UI element recognition, and privacy filtering—allowing LUNA to understand visual desktop context without transmitting screenshots to cloud servers.

---

## 2. Conceptual Pipeline (Mermaid)

```mermaid
flowchart LR
    REQ["Screen / Doc Vision Request"] --> SEC["Security & Privacy Guard\n(TCC Check + Sensitive App Blocklist)"]
    SEC -->|Blocked App| DENY["Abort & Report Protected Window"]
    SEC -->|Allowed| CAP["Screen / Window / Region Capture\n(mss / ScreenCaptureKit)"]
    CAP --> PRE["OpenCV Pre-Processing\n(DPI Scale, Crop, Resize)"]
    PRE --> ROUTE{"Task Type?"}
    ROUTE -->|Text / Code / Scanned PDF| OCR["glm-ocr:latest (2.7 GB)"]
    ROUTE -->|UI / Charts / Scene VQA| VLM["qwen3-vl:4b (3.3 GB)"]
    OCR --> OUT["Structured Text / Bounding Boxes / Answer"]
    VLM --> OUT
    CAP -.->|Immediate Post-Inference Wipe| WIPE["Volatile RAM Cleared"]
```

---

## 3. Core Architectural Principles

1. **On-Demand Only (No Ambient Surveillance):** LUNA never captures screenshots continuously in the background unless an explicitly user-approved automation trigger requires region polling (`PROPOSED`).
2. **Volatile Memory Lifecycle:** Captured frames stay in RAM only for the duration of pre-processing and model inference, then are zeroed/released—never silently cached on SSD.
3. **Sensitive Content Protection:** Before pixels are captured or sent to a VLM, check the active window's bundle ID / process name / title against a sensitive blocklist (password managers, Keychain, incognito/private browser windows, user-defined blacklists).
4. **Specialized Model Separation:** Route pure text/table extraction to `glm-ocr:latest` (2.7 GB) rather than wasting memory/compute on a general VLM, and reserve `qwen3-vl:4b` (3.3 GB) for semantic visual reasoning.

---

## 4. Related Documentation

- [FEATURE_SCREEN_TOOLS_AND_VISION.md](../02_Feature_Documentation/FEATURE_SCREEN_TOOLS_AND_VISION.md) — Complete 24-section feature specification.
- [SCREEN_CAPTURE_OCR_AND_VISUAL_GROUNDING.md](./SCREEN_CAPTURE_OCR_AND_VISUAL_GROUNDING.md) — Retina DPI math, `mss`/OpenCV mechanics, and UI grounding.
- [COMPUTER_CONTROL_ARCHITECTURE.md](../06_Computer_Control/COMPUTER_CONTROL_ARCHITECTURE.md) — How Vision acts as Tier 3 fallback for UI automation.
- [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) — Details on `glm-ocr:latest` and `qwen3-vl:4b`.
- [PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md](../09_Security_and_Privacy/PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md) — Screen prompt-injection and PII protections.
