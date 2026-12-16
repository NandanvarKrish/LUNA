# Feature: AI Assistant and Intelligence

## 1. Overview
The **AI Assistant and Intelligence** feature is LUNA's central cognitive core. It transforms raw user utterances (voice or text) and environmental signals into structured intent, multi-step plans, verified tool invocations, synthesized answers, and transparent recovery reports—running entirely on local AI models without mandatory cloud dependencies.

## 2. Purpose
To provide genuine, reliable problem-solving and task execution across the user's desktop, bridging natural human language with deterministic local tools, memory, vision, and OS operations.

## 3. Problem Statement
Conventional AI assistants are stateless text-prediction wrappers that:
- Rely on cloud APIs that expose private user data and fail offline.
- Hallucinate task completion ("I updated your settings") without executing or verifying real actions.
- Lack awareness of local context, hardware memory limits, or multi-step dependencies.

## 4. Goals
- Deliver accurate local Natural-Language Understanding (NLU), reasoning, and tool calling on 4B–9B parameter local models.
- Intelligently route requests to the smallest sufficient local model (general vs coding vs vision vs OCR).
- Decompose complex requests into verifiable, permission-gated execution steps.
- Strictly enforce post-action verification and honest failure/uncertainty reporting.

## 5. Detailed Functionality
- **Natural-Language Understanding & Intent Recognition:** Classify requests into conversational Q&A, single-tool action, multi-step workflow, screen/file query, or clarification needed.
- **Conversational Intelligence & Context Awareness:** Combine active session turns, retrieved long-term memory, active app/window metadata, and optional screen context within strict token budgets.
- **Reasoning & Decision-Making:** Evaluate preconditions, risk tier, missing parameters, and whether tools or purely textual reasoning are required.
- **Task Decomposition & Multi-Step Execution:** Break compound goals (e.g., *"Summarize these PDFs, rename them, and schedule a reminder"*) into an ordered execution graph with intermediate state passing.
- **Tool Calling:** Emit schema-validated JSON/typed tool invocations with explicit argument validation before reaching [Security & Privacy](./FEATURE_SECURITY_AND_PRIVACY.md).
- **Intelligent Model Selection:** Dynamically route tasks across local models (e.g., `qwen2.5-coder:7b` for code/scripts, `qwen3-vl:4b` for visual tasks, `qwen3.5:9b` for deep reasoning, `qwen3:8b` for lighter general tasks).
- **Response Generation & Conversation Management:** Stream concise, voice-friendly or rich markdown responses; maintain branching/threaded sessions, summarization of old turns, and cancellation.
- **Error Recovery & Result Verification:** Inspect tool exit codes and post-conditions; retry safe transient errors, choose approved fallbacks, or explain partial completion honestly.

## 6. User Experience
Users issue a single natural request—via wake-word, push-to-talk, command palette, or chat panel—and observe live progress states (`Understanding` → `Planning` → `Awaiting Approval` → `Executing` → `Verifying` → `Done/Failed`). Every action requiring permission surfaces an inline preview before execution.

## 7. Voice Interaction
- Spoken queries arrive via [Voice Activation and Control](./FEATURE_VOICE_ACTIVATION_AND_CONTROL.md) as transcribed text plus confidence/language metadata.
- Responses intended for TTS are formatted concisely (avoiding raw markdown tables or unpronounceable file hashes) and streamed sentence-by-sentence to reduce time-to-first-audio.
- Supports barge-in cancellation mid-reasoning or mid-response.

## 8. Text and Visual Interaction
- Full rich-text chat panel and quick command palette (`Cmd+Space`-style launcher, exact shortcut `UNDECIDED`).
- Displays structured reasoning/plan cards, clickable file paths, diff previews, tool-call traces, and confirmation dialogs.

## 9. Internal Working Mechanism
1. **Input Normalization:** Receive text/transcript + session ID + active context metadata.
2. **Context Assembly:** Query [Memory and Knowledge](./FEATURE_MEMORY_AND_KNOWLEDGE.md) for top-K relevant memories/docs within a strict prompt token cap (e.g., 4k–8k tokens depending on model RAM budget).
3. **Intent & Complexity Triage:** Fast heuristic + lightweight classifier/router decides model target and whether tools are needed.
4. **Plan-Act-Verify Loop:**
   - Generate structured plan or next tool call.
   - Pass tool call to **Security & Permission Engine** for policy check / user confirmation.
   - Execute tool via **LUNA Core** dispatcher.
   - Run **Post-Action Verifier** on actual returned state.
   - Feed verified observation back to LLM until goal is achieved, blocked, or budget exhausted.
5. **Truthfulness Gate:** Final response generator is constrained to report only verified tool results and clearly flag unverified or failed steps.

## 10. Architecture
Implements the **AI Intelligence Engine** interacting closely with **LUNA Core**, **Model Runtime Layer**, **Memory Engine**, **Knowledge Retrieval Engine**, **Security and Permission Engine**, and **Plugin and Tool Engine**. See [AI_ARCHITECTURE.md](../03_AI_Intelligence/AI_ARCHITECTURE.md) and [AGENT_EXECUTION_AND_TOOL_CALLING.md](../03_AI_Intelligence/AGENT_EXECUTION_AND_TOOL_CALLING.md).

## 11. Required Components
- Prompt & Context Assembler (with token budgeter)
- Intent Classifier & Model Router
- Structured Tool-Call Parser & Schema Validator
- Multi-Step Plan Executor / State Machine
- Post-Action Verification Engine
- Conversation State & Compaction Manager

## 12. AI Models and Runtime
- **Candidate Local Models (Existing Ollama Inventory):**
  - `qwen3.5:9b` (7.6 GB) — primary general reasoning & complex multi-step planning (`PROPOSED`).
  - `qwen3:8b` (5.2 GB) — lighter general reasoning alternative (`PROPOSED`).
  - `qwen2.5-coder:7b` (4.7 GB) — code generation, scripting, automation synthesis (`PROPOSED`).
  - `qwen3-vl:4b` (3.3 GB) & `glm-ocr:latest` (2.7 GB) — delegated visual/OCR sub-tasks (`PROPOSED`).
- **Candidate Runtimes (`UNDECIDED`):** Ollama, `llama.cpp`, or Apple MLX via a unified runtime abstraction.
- **Concurrency Rule (`PROPOSED`):** Max 1–2 resident models in 16 GB unified memory; swap cleanly via LRU/priority eviction.

## 13. Technologies and Libraries
- Backend orchestration: Python + FastAPI or Rust (`UNDECIDED`).
- Schema validation: Pydantic (Python) or Serde + JSON Schema (Rust) (`UNDECIDED`).
- Inference client: OpenAI-compatible local HTTP / native `ollama` / `mlx-lm` / `llama-cpp` bindings (`UNDECIDED`).

## 14. Data Flow
`User Input` → `LUNA Core` → `Memory/Context Retrieval` → `Model Router` → `Local LLM Inference` → `Tool Call Proposal` → `Security Policy & Confirmation` → `Tool Execution` → `Post-Condition Verification` → `Truthful Response + Memory Update`.

## 15. Permissions
The AI engine itself holds **zero direct OS or filesystem privileges**; it can only *propose* typed tool calls that are independently authorized by [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md).

## 16. Security and Privacy
- **Prompt Injection Defense:** Untrusted content from webpages, PDFs, emails, or OCR text is wrapped as data-only context and cannot directly elevate tool permissions.
- **No Cloud Leakage:** Core inference remains strictly local; external web/API tools require explicit authorization.
- **Auditability:** Every prompt summary, model chosen, tool invocation, and verification outcome is logged locally.

## 17. Dependencies
- Depends on: Model Runtime Layer, [Memory and Knowledge](./FEATURE_MEMORY_AND_KNOWLEDGE.md), [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md), [System Monitoring](./FEATURE_SYSTEM_MONITORING.md) (memory pressure signals).
- Depended on by: All user-facing LUNA features (4.2–4.15).

## 18. Error Handling
- **Malformed Tool JSON:** Auto-repair/re-prompt once with schema feedback; fail cleanly if repeated.
- **Model OOM / Load Failure:** Evict idle models, fall back to smaller model (`qwen3:8b`), or report resource exhaustion.
- **Infinite Loop / Step Limit:** Hard cap on reasoning iterations (e.g., max 8–12 steps) with clean summary of progress made.

## 19. Performance Requirements
- Simple local intent/chat first-token latency: target < 1.5 s on Apple M5 when model is warm (`PROPOSED` benchmark target).
- Cold model swap penalty minimized through smart routing and avoiding unnecessary model switches.

## 20. Testing and Acceptance Criteria
- Unit tests for tool schema validation, token budgeting, and loop termination.
- Automated AI eval suite testing multi-step planning, prompt-injection resistance, and **zero false-completion claims** when mocked tools fail ([AI_VOICE_AND_ACTION_VERIFICATION.md](../15_Testing_and_Quality/AI_VOICE_AND_ACTION_VERIFICATION.md)).

## 21. Limitations
- Local 4B–9B models have lower reasoning depth and smaller reliable tool-calling context windows than massive frontier cloud models; prompts and tool schemas must stay concise and well-typed.
- Sequential switching between 7.6 GB and 4.7 GB models on 16 GB RAM adds multi-second latency.

## 22. Future Scope
- Speculative decoding or draft-model acceleration on Apple Silicon.
- User-customizable persona profiles and local fine-tuned intent routers (`FUTURE`).

## 23. Related Documentation
- [AI_ARCHITECTURE.md](../03_AI_Intelligence/AI_ARCHITECTURE.md)
- [MODEL_ROUTING_AND_ORCHESTRATION.md](../03_AI_Intelligence/MODEL_ROUTING_AND_ORCHESTRATION.md)
- [AGENT_EXECUTION_AND_TOOL_CALLING.md](../03_AI_Intelligence/AGENT_EXECUTION_AND_TOOL_CALLING.md)
- [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md)
- [RESOURCE_MANAGEMENT.md](../12_Local_Infrastructure/RESOURCE_MANAGEMENT.md)

## 24. Decision Status
- Core local intelligence without mandatory cloud & truthful verification: `CONFIRMED`
- Specific model assignments, routing heuristics, and runtime choice: `PROPOSED` / `UNDECIDED` (`OQ-07`, `OQ-10`)
