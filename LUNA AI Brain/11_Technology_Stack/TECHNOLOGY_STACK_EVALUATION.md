# TECHNOLOGY STACK EVALUATION

> **Decision Status:** `UNDECIDED` (All Candidate Technologies Pending Owner Approval)  
> **Rule:** Never treat historical LUNA v1 candidates (React, Tauri, Python, JSON, Gemini API) as automatically approved. Gemini API & flat JSON are explicitly `LEGACY` (rejected for core).

---

## 1. Master Technology Candidate Summary

| Layer | Candidate Technologies | Evaluation Document | Current Status |
|---|---|---|---|
| **Desktop Shell** | Tauri 2 (vs Electron, Native SwiftUI/AppKit) | [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](./FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) | `UNDECIDED` (`OQ-05`) |
| **Frontend UI** | React, TypeScript, Vite, Tailwind CSS, Zustand, Framer Motion, Lucide | [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](./FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) | `UNDECIDED` (`OQ-05`) |
| **Backend & System Layer** | Rust (Tauri host) + Python / FastAPI sidecar (vs pure Rust or pure Python) | [BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md](./BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md) | `UNDECIDED` (`OQ-06`) |
| **Local AI Runtime** | Ollama, `llama.cpp`, Apple `MLX` (via unified abstraction) | [BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md](./BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md) | `UNDECIDED` (`OQ-07`) |
| **Voice Stack** | `Parakeet TDT`, `Faster-Whisper`, `OmniVoice`/`VoiceStudio`, `openWakeWord`, `Silero VAD`, `DeepFilterNet`, `sounddevice` | [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) | `UNDECIDED` (`OQ-11`, `OQ-12`, `OQ-13`) |
| **Memory & Storage** | SQLite + FTS5 + `sqlite-vec` (replacing `LEGACY` JSON) | [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](./DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md) | `PROPOSED` / `UNDECIDED` (`OQ-08`) |
| **Computer Interaction** | macOS AppleScript/JXA + `AXUIElement`; Win PowerShell + UIA; Linux D-Bus + AT-SPI; `PyAutoGUI` fallback | [OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](../06_Computer_Control/OS_INTEGRATION_MACOS_WINDOWS_LINUX.md) | `UNDECIDED` (`OQ-02`) |
| **Screen & Browser** | `mss`, `OpenCV`, `Playwright` | [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](./DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md) | `UNDECIDED` |
| **Document Processing** | `PyMuPDF`, `python-docx` | [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](./DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md) | `UNDECIDED` |
| **Legacy Cloud AI (`LEGACY`)** | Gemini API (`LUNA v1`) | [LEGACY_MAXX_AND_V1_CONTEXT.md](../01_Product_Foundation/LEGACY_MAXX_AND_V1_CONTEXT.md) | `LEGACY` (Rejected for Core) |

---

## 2. Evaluation Criteria Applied Across All Layers

Every candidate is scored against LUNA's confirmed requirements:
1. **16 GB Unified Memory Efficiency:** Low baseline idle footprint so RAM goes to local AI models.
2. **Offline & Local-First Compatibility:** Zero mandatory cloud services.
3. **Cross-Platform vs macOS-First Fit:** Clean abstraction over macOS Apple Silicon now, Windows/Linux later.
4. **Security & Isolation:** Clean separation between UI, AI reasoning, OS control, and plugins.
5. **Maintainability & Packaging:** Practical installer size and dependency reliability for end users.

---

## 3. Related Documentation

- [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](./FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) — Detailed desktop UI evaluation.
- [BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md](./BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md) — Rust, Python, FastAPI, Ollama, llama.cpp, MLX.
- [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](./DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md) — SQLite, `sqlite-vec`, Playwright, `mss`, OpenCV, PyMuPDF, `python-docx`.
- [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) — Architectural subsystems supported by these stacks.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-05` through `OQ-08`.
