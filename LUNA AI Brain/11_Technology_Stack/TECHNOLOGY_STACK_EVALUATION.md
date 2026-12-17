# TECHNOLOGY STACK EVALUATION

> **Decision Status:** `CONFIRMED` (Initialization Stack Approved 2026-12-18 via `DEC-022` / [OWNER_DECISION_PACKET.md](../OWNER_DECISION_PACKET.md)) | `OPEN` (Apple M5 Benchmarks `OQ-10`–`OQ-12`, `OQ-15` & Transitive PDF License Check `OQ-22`)  
> **Rule:** Never treat historical LUNA v1 candidates (React, Tauri, Python, JSON, Gemini API) as automatically approved. Gemini API & flat JSON are explicitly `LEGACY` (rejected for core).

---

## 1. Master Technology Candidate Summary

| Layer | Candidate Technologies | Evaluation Document | Current Status |
|---|---|---|---|
| **Desktop Shell** | **Tauri 2** (vs Electron, Native SwiftUI/AppKit) | [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](./FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) | `CONFIRMED` (`DEC-013`) |
| **Frontend UI** | **React, TypeScript, Vite, Tailwind CSS** | [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](./FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) | `CONFIRMED` (`DEC-013`) |
| **Backend & System Layer** | **Rust Core + Python AI/ML Sidecar** (UDS / token IPC) | [BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md](./BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md) | `CONFIRMED` (`DEC-014`) |
| **Local AI Runtime** | **Ollama initially** (behind swappable `ModelRuntime` abstraction) | [BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md](./BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md) | `CONFIRMED` (`DEC-012`) |
| **Voice Stack** | `Parakeet TDT`, `Faster-Whisper`, `OmniVoice`/`VoiceStudio`, `openWakeWord`, `Silero VAD`, `DeepFilterNet`, `sounddevice` | [LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md](../04_Voice_Intelligence/LOCAL_VOICE_MODELS_AND_VOICESTUDIO.md) | `CONFIRMED` Strategy (`DEC-016`, `DEC-017`) / `OPEN` Benchmarks (`OQ-11`, `OQ-12`) |
| **Memory & Storage** | **SQLite + FTS5 + TOML/JSON** (`sqlite-vec` deferred to post-Phase 2 `OQ-15`) | [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](./DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md) | `CONFIRMED` (`DEC-015`) / `OPEN` (`OQ-15`) |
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

- [MASTER_PLAN.md](../MASTER_PLAN.md) — Section 21 Proposed Initialization Technical Stack (`DEC-022`).
- [APPLE_M5_BENCHMARK_REPORT.md](../12_Local_Infrastructure/APPLE_M5_BENCHMARK_REPORT.md) — Read-only Apple M5 Ollama benchmarks (`think=false` finding) & voice runtime gaps.
- [OQ10_TOOL_CALLING_BENCHMARK_REPORT.md](../12_Local_Infrastructure/OQ10_TOOL_CALLING_BENCHMARK_REPORT.md) — 32-case tool-calling accuracy benchmark (`qwen3:8b` vs `qwen2.5-coder:7b`).
- [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](./FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) — Detailed desktop UI evaluation.
- [BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md](./BACKEND_RUNTIME_AND_AI_INFRASTRUCTURE_CANDIDATES.md) — Rust, Python, FastAPI, Ollama, llama.cpp, MLX.
- [DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md](./DATA_AUTOMATION_AND_WEB_TECH_CANDIDATES.md) — SQLite, `sqlite-vec`, Playwright, `mss`, OpenCV, PyMuPDF, `python-docx`.
- [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) — Architectural subsystems supported by these stacks.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-05` through `OQ-08`.
