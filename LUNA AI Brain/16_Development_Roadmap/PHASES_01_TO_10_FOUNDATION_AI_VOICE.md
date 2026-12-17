# PLANNING PHASES 01 TO 10: FOUNDATION, AI, AND VOICE

> **Decision Status:** `PROPOSED` (Planning Roadmap Phases 1–10)

---

### Phase 01: Product Vision and Identity
- **Modules:** Vision statement, product identity evaluation (AI Assistant vs AI Operating Layer vs AI-Native Environment), legacy MAXX/v1 boundary separation.
- **Goals:** Lock core value proposition and select official v1 product identity.
- **Required Decisions:** `OQ-01` (v1 MVP staging of AI-Native Computing Environment per `DEC-002`), `OQ-04` (Legacy archive disposition).
- **Dependencies:** Owner product directives (`DEC-001`–`DEC-009`).
- **Expected Deliverables:** Finalized [PRODUCT_VISION.md](../01_Product_Foundation/PRODUCT_VISION.md) and [PRODUCT_IDENTITY.md](../01_Product_Foundation/PRODUCT_IDENTITY.md).
- **Completion Criteria:** Owner signs off on v1 identity option in [DECISION_LOG.md](../19_Decisions_and_Planning/DECISION_LOG.md).

### Phase 02: Target Users and Use Cases
- **Modules:** User personas, primary daily workflows, target platform priority.
- **Goals:** Define who v1 serves first and concrete end-to-end acceptance scenarios.
- **Required Decisions:** `OQ-02` (Primary launch persona for macOS-first MVP per `DEC-021`).
- **Dependencies:** Phase 01.
- **Expected Deliverables:** Approved [TARGET_USERS_AND_USE_CASES.md](../01_Product_Foundation/TARGET_USERS_AND_USE_CASES.md).
- **Completion Criteria:** Top 3–5 hero workflows ratified with clear offline/online expectations.

### Phase 03: Feature Inventory
- **Modules:** Complete 15-domain capability catalog preserving all original LUNA/MAXX features.
- **Goals:** Guarantee zero silent feature loss across product evolution.
- **Required Decisions:** Confirm completeness of [COMPLETE_FEATURE_CATALOG.md](../02_Feature_Documentation/COMPLETE_FEATURE_CATALOG.md).
- **Dependencies:** Phases 01–02.
- **Expected Deliverables:** Signed-off master feature inventory.
- **Completion Criteria:** All 15 domains accounted for with owner agreement.

### Phase 04: Feature Specifications
- **Modules:** 24-section specifications for all 15 feature domains.
- **Goals:** Specify user experience, internals, permissions, failure modes, and acceptance tests for every feature.
- **Required Decisions:** Review edge cases & limitations in `02_Feature_Documentation/`.
- **Dependencies:** Phase 03.
- **Expected Deliverables:** All 15 `FEATURE_*.md` specs reviewed.
- **Completion Criteria:** No vague placeholders; security and offline behavior defined for each feature.

### Phase 05: Product Prioritization
- **Modules:** Tier 0–3 prioritization matrix, MVP cutline, post-MVP sequencing.
- **Goals:** Prevent scope explosion and isolate Gaming Hub / Plugins to appropriate tiers.
- **Required Decisions:** `OQ-03` (MVP cutline approval).
- **Dependencies:** Phases 02–04.
- **Expected Deliverables:** Approved [FEATURE_PRIORITIZATION.md](../02_Feature_Documentation/FEATURE_PRIORITIZATION.md).
- **Completion Criteria:** Clear v1 MVP vs v1.x vs `FUTURE` feature list frozen.

### Phase 06: AI Intelligence Architecture
- **Modules:** NLU/intent triage, context assembler, verification gate, error recovery.
- **Goals:** Design cognitive loop tailored to local 4B–9B models rather than cloud frontier APIs.
- **Required Decisions:** Context token caps and fast-path routing boundaries.
- **Dependencies:** Phases 04–05.
- **Expected Deliverables:** Approved [AI_ARCHITECTURE.md](../03_AI_Intelligence/AI_ARCHITECTURE.md).
- **Completion Criteria:** Architecture enforces post-action verification and zero false-completion claims.

### Phase 07: Local AI Models and Runtime
- **Modules:** Ollama model audit (`qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest`), runtime abstraction (`Ollama` vs `llama.cpp` vs `MLX`), benchmark suite.
- **Goals:** Benchmark existing local models before downloading anything new; enforce `:cloud` exclusion.
- **Required Decisions:** `OQ-07` (Runtime), `OQ-10` (Model role assignments), `OQ-14` (`:cloud` exclusion).
- **Dependencies:** Phase 06, Apple M5 benchmark access.
- **Expected Deliverables:** Completed benchmark report & [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md).
- **Completion Criteria:** Empirical TTFT, tok/s, tool-call accuracy, and 16 GB RAM numbers recorded for all 5 models.

### Phase 08: Agent and Task Orchestration
- **Modules:** Typed tool contracts, Plan-Act-Verify state machine, bounded tool injection, loop limits.
- **Goals:** Make multi-step local tool execution deterministic, cancellable, and prompt-injection-resistant.
- **Required Decisions:** Max step limits, retry policies, and untrusted observation tagging.
- **Dependencies:** Phases 06–07.
- **Expected Deliverables:** Approved [AGENT_EXECUTION_AND_TOOL_CALLING.md](../03_AI_Intelligence/AGENT_EXECUTION_AND_TOOL_CALLING.md) & [MODEL_ROUTING_AND_ORCHESTRATION.md](../03_AI_Intelligence/MODEL_ROUTING_AND_ORCHESTRATION.md).
- **Completion Criteria:** Tool contract schema and 1–2 concurrent model swap rules verified on paper.

### Phase 09: Voice Intelligence
- **Modules:** Wake-word (`openWakeWord`), PTT, `Silero VAD`, `DeepFilterNet`, `sounddevice`, cached STT models (`Parakeet`, `Faster-Whisper`, `Whisper Tiny`), `OmniVoice`/VoiceStudio evaluation.
- **Goals:** Validate cached HF voice snapshots, verify VoiceStudio API feasibility, and solve 7 GB OmniVoice vs 16 GB RAM contention.
- **Required Decisions:** `OQ-11` (VoiceStudio/OmniVoice path), `OQ-12` (Default STT), `OQ-13` (Activation mode & continuous listening).
- **Dependencies:** Phase 07, Resource Management constraints.
- **Expected Deliverables:** Voice benchmarks & finalized [VOICE_ARCHITECTURE.md](../04_Voice_Intelligence/VOICE_ARCHITECTURE.md).
- **Completion Criteria:** Verified STT WER/latency and feasible TTS RAM plan on 16 GB M5.

### Phase 10: Personality and Conversation
- **Modules:** Spoken vs visual response formatting, barge-in context truncation, Incognito mode, honesty phrasing.
- **Goals:** Ensure voice output is crisp while visual chat remains rich and strictly truthful.
- **Required Decisions:** Default verbosity & spoken confirmation style.
- **Dependencies:** Phases 06, 09.
- **Expected Deliverables:** Approved [PERSONALITY_AND_CONVERSATION_DESIGN.md](../03_AI_Intelligence/PERSONALITY_AND_CONVERSATION_DESIGN.md).
- **Completion Criteria:** Prompt guidelines cover verified, partial, unverified, and offline response templates.

---

## Related Documentation

- [DEVELOPMENT_ROADMAP.md](./DEVELOPMENT_ROADMAP.md) — Master 28-phase overview.
- [PHASES_11_TO_20_VISION_OS_MEMORY.md](./PHASES_11_TO_20_VISION_OS_MEMORY.md) — Next 10 phases.
- [PHASES_21_TO_28_SECURITY_STACK_REVIEW.md](./PHASES_21_TO_28_SECURITY_STACK_REVIEW.md) — Final 8 phases.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Open decisions referenced above.
