# GLOSSARY

> **Status:** `VERIFIED` Shared Terminology Reference for LUNA Engineers and AI Agents

---

## A–C

- **Accessibility Tree (AX / UIA / AT-SPI):** Structured hierarchy of UI controls (buttons, text fields, windows) exposed by operating systems (`AXUIElement` on macOS, UI Automation on Windows, AT-SPI on Linux) for assistive and automation tools.
- **Action Verification:** Mandatory post-execution check confirming whether a requested OS, file, or tool action actually achieved its intended state before LUNA reports success.
- **AI Assistant (Identity Option A):** Product model where LUNA functions as an intelligent companion app layered alongside existing OS workflows. See [PRODUCT_IDENTITY.md](../01_Product_Foundation/PRODUCT_IDENTITY.md).
- **AI-Native Computing Environment (Identity Option C):** Long-term product concept where desktop workflows and workspaces are natively organized around AI intent.
- **AI Operating Layer (Identity Option B):** Product model where LUNA acts as a cross-cutting orchestration, context, automation, and permission layer over the OS.
- **Barge-In:** Ability for a user to interrupt LUNA mid-speech (TTS playback) using voice (detected by VAD) or hotkey, immediately halting audio output and capturing the new utterance.

## D–L

- **DeepFilterNet:** Neural speech enhancement / noise suppression library candidate for cleaning microphone audio prior to STT.
- **Capability Token / Permission Scope:** Explicit, least-privilege authorization grant specifying which subsystem, tool, path, or domain an action or plugin may access.
- **Faster-Whisper:** CTranslate2-accelerated implementation of OpenAI Whisper for fast local speech-to-text; `base` and `large-v3-turbo-ct2` entries exist in the local HF cache.
- **FTS5:** SQLite's built-in Full-Text Search version 5 module used for fast keyword/BM25 retrieval over local notes, files, and memory.
- **GGUF:** Binary quantized model file format used by `llama.cpp` and Ollama.
- **Grounded Action:** An action anchored to verified UI elements, exact file paths, or live OS state rather than unverified LLM guesses.
- **Hybrid Retrieval:** Combining lexical search (e.g., SQLite FTS5) with semantic vector similarity (e.g., `sqlite-vec`) and recency/metadata ranking.
- **IPC (Inter-Process Communication):** Mechanism by which LUNA's desktop frontend, core orchestrator, model runtime, and sandboxed plugins exchange messages.
- **LEGACY:** Label marking concepts, names (**MAXX**), or older prototype patterns (LUNA v1 JSON storage, Gemini API) that are not approved for rebuilt local-first LUNA.
- **Local-First:** Architectural rule requiring core AI reasoning, voice, vision, memory, and automation to run on local hardware without mandatory cloud dependencies.

## M–R

- **MAXX:** Former project name prior to **LUNA**. See [LEGACY_MAXX_AND_V1_CONTEXT.md](../01_Product_Foundation/LEGACY_MAXX_AND_V1_CONTEXT.md).
- **MLX:** Apple's machine learning framework optimized for Apple Silicon unified memory (`mlx-lm`, `mlx-vlm`).
- **Model Residency:** Keeping an AI model loaded in unified RAM/VRAM ready for inference versus unloading/evicting it to reclaim memory.
- **Model Router:** Component inside the AI Intelligence Engine that selects the smallest capable local model (e.g., general reasoning vs coding vs vision vs OCR) for a given task.
- **OmniVoice:** Local TTS model (`k2-fsa/OmniVoice`) observed in the local Hugging Face cache; tested via VoiceStudio (~7 GB peak RAM during generation).
- **openWakeWord:** Open-source local wake-word detection library candidate for hands-free voice activation.
- **Parakeet TDT:** NVIDIA NeMo FastConformer-TDT speech recognition model (`sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8` observed in local HF cache).
- **Prompt Injection:** Adversarial text embedded inside a webpage, document, filename, or screen UI attempting to hijack LUNA's LLM into executing unauthorized tools.
- **Push-to-Talk (PTT):** Manual hotkey or UI button hold/toggle that records speech only when explicitly triggered by the user.
- **RAG (Retrieval-Augmented Generation):** Retrieving relevant local documents, memories, or conversation history into the LLM's context window before answering.

## S–Z

- **Sandbox:** Isolated execution environment restricting filesystem, network, and OS privileges for plugins or untrusted scripts.
- **Silero VAD:** Lightweight neural Voice Activity Detection model candidate used to detect speech start/end in real-time audio streams.
- **`sqlite-vec`:** Lightweight SQLite extension candidate for local vector similarity search inside the same database file as relational data and FTS5.
- **STT / TTS:** Speech-to-Text (audio → text) and Text-to-Speech (text → audio).
- **TCC (Transparency, Consent, and Control):** macOS privacy subsystem governing Microphone, Screen Recording, Accessibility, Full Disk Access, and Automation permissions.
- **Tool Calling:** Structured mechanism where the AI Intelligence Engine emits typed, schema-validated tool invocations executed by LUNA Core through the Security & Permission Engine.
- **Unified Memory:** Apple Silicon memory architecture (16 GB on owner's M5) shared dynamically between CPU, GPU (Metal), Neural Engine, and macOS.
- **VoiceStudio:** Open-source local TTS/voice application tested by the owner on macOS (~7 GB generation RAM); API availability for LUNA integration is unverified.
- **VQA (Visual Question Answering):** Answering user questions about a screenshot or image using a local vision-language model (e.g., `qwen3-vl:4b`).

---

## Related Documentation

- [README.md](../README.md) — Status label definitions (`CONFIRMED`, `PROPOSED`, `UNDECIDED`, `FUTURE`, `LEGACY`, `IMPLEMENTED`, `VERIFIED`).
- [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) — Architectural use of these subsystem terms.
- [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) — Details on all named models.
- [DECISION_LOG.md](../19_Decisions_and_Planning/DECISION_LOG.md) — Formal decisions referencing these concepts.
