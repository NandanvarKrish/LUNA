# PLANNING PHASES 21 TO 28: SECURITY, STACK, QUALITY, AND FINAL APPROVAL

> **Decision Status:** `PROPOSED` (Planning Roadmap Phases 21–28)

---

### Phase 21: Security and Privacy
- **Modules:** Zero-trust Policy Enforcement Point, T0–T3 risk tiers, capability tokens, prompt-injection tagging, immutable audit log, threat model.
- **Goals:** Ensure no AI, automation, or plugin call can mutate files, OS state, or network without deterministic policy checks.
- **Required Decisions:** `OQ-17` (Default confirmation granularity), `OQ-18` (Screen privacy blocklist).
- **Dependencies:** Phases 11–20.
- **Expected Deliverables:** Approved [SECURITY_ARCHITECTURE.md](../09_Security_and_Privacy/SECURITY_ARCHITECTURE.md), [PERMISSIONS_SANDBOXING_AND_AUDIT.md](../09_Security_and_Privacy/PERMISSIONS_SANDBOXING_AND_AUDIT.md), and [PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md](../09_Security_and_Privacy/PRIVACY_DATA_GOVERNANCE_AND_THREAT_MODEL.md).
- **Completion Criteria:** Every tool risk tier and threat mitigation reviewed with zero bypass paths.

### Phase 22: Plugin and Extension Architecture
- **Modules:** Declarative plugin manifest, capability consent UI, isolated IPC/MCP/WASM sandbox, crash containment.
- **Goals:** Design safe extensibility without jeopardizing Core stability or privacy.
- **Required Decisions:** `OQ-19` (Defer third-party plugins to post-MVP vs build sandbox in v1; choose subprocess/MCP vs WASM).
- **Dependencies:** Phase 21.
- **Expected Deliverables:** Approved [PLUGIN_AND_EXTENSION_ARCHITECTURE.md](../14_Integrations_and_Plugins/PLUGIN_AND_EXTENSION_ARCHITECTURE.md).
- **Completion Criteria:** Manifest schema, permission consent, and isolation boundary finalized.

### Phase 23: UI/UX and Desktop Experience
- **Modules:** Ambient voice pill/tray, command palette, main workspace window, live execution traces, confirmation diff cards, WCAG accessibility & hardware privacy indicators.
- **Goals:** Align UI surfaces with chosen Product Identity (`OQ-01`) and multimodal parity.
- **Required Decisions:** Finalize UI surface hierarchy per `OQ-01`.
- **Dependencies:** Phases 01, 10, 21.
- **Expected Deliverables:** Approved `13_UI_UX/` specifications and wireframes/flows.
- **Completion Criteria:** Voice, keyboard-only, and approval UX flows cover every MVP feature.

### Phase 24: Software Architecture and Technology Stack
- **Modules:** 16-subsystem boundaries, IPC contracts, frontend shell (`Tauri 2` + `React` + `TS`), backend split (`Rust` + `Python/FastAPI`), AI runtime, storage, and OS libraries.
- **Goals:** Lock the concrete implementation technology stack and subsystem contracts.
- **Required Decisions:** `OQ-05` (Desktop shell/UI), `OQ-06` (Backend split), `OQ-07` (AI runtime), `OQ-09` (16-subsystem approval).
- **Dependencies:** Phases 06–23.
- **Expected Deliverables:** Finalized [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) & [TECHNOLOGY_STACK_EVALUATION.md](../11_Technology_Stack/TECHNOLOGY_STACK_EVALUATION.md).
- **Completion Criteria:** All `UNDECIDED` stack items resolved and logged in `DECISION_LOG.md`.

### Phase 25: Infrastructure, Deployment and Maintenance
- **Modules:** Packaging (`.dmg`/notarization, Win/Linux installers), first-run local model discovery (avoiding duplicate pulls), schema migrations, backup/restore, uninstall & data wipe.
- **Goals:** Ensure reliable installation, upgrades, and clean removal on real user machines.
- **Required Decisions:** `OQ-16` (Minimum supported hardware spec), model onboarding flow.
- **Dependencies:** Phases 07, 09, 20, 24.
- **Expected Deliverables:** Approved [PACKAGING_DISTRIBUTION_AND_UPDATES.md](../17_Deployment_and_Maintenance/PACKAGING_DISTRIBUTION_AND_UPDATES.md) & [OPERATIONS_MAINTENANCE_AND_MIGRATIONS.md](../17_Deployment_and_Maintenance/OPERATIONS_MAINTENANCE_AND_MIGRATIONS.md).
- **Completion Criteria:** Signing/TCC preservation and zero-duplicate-download onboarding designed.

### Phase 26: Testing and Quality Engineering
- **Modules:** 5-layer test pyramid, anti-hallucination eval harness, voice WER/barge-in benchmarks, security red-team suite, 16 GB soak tests, structured local logging.
- **Goals:** Establish objective quality gates before any feature can be marked `IMPLEMENTED` / `VERIFIED`.
- **Required Decisions:** Acceptance thresholds (TTFT, WER, peak RAM, 0% false-completion tolerance).
- **Dependencies:** Phases 07, 09, 21, 24.
- **Expected Deliverables:** Approved [TESTING_STRATEGY.md](../15_Testing_and_Quality/TESTING_STRATEGY.md), [AI_VOICE_AND_ACTION_VERIFICATION.md](../15_Testing_and_Quality/AI_VOICE_AND_ACTION_VERIFICATION.md), and [OBSERVABILITY_LOGGING_AND_RELIABILITY.md](../15_Testing_and_Quality/OBSERVABILITY_LOGGING_AND_RELIABILITY.md).
- **Completion Criteria:** Clear CI and local verification standards defined for coding agents.

### Phase 27: Development Roadmap and Documentation
- **Modules:** Milestone sprint plan, `AGENTS.md` coding workflows, complete **LUNA AI Brain** cross-link integrity.
- **Goals:** Ensure documentation network is 100% synchronized with all resolved decisions prior to coding.
- **Required Decisions:** Confirm sprint sequence (vertical slice vs subsystem-by-subsystem).
- **Dependencies:** Phases 01–26.
- **Expected Deliverables:** Updated `LUNA AI Brain`, zero unresolved blockers in `OPEN_QUESTIONS.md`.
- **Completion Criteria:** Link audit passes, zero orphan docs, all decisions logged.

### Phase 28: Final Architecture Review and Approval
- **Modules:** End-to-end architecture walkthrough, risk sign-off (16 GB RAM, OmniVoice, TCC, licensing), formal go/no-go gate.
- **Goals:** Obtain explicit project owner sign-off to transition from Planning to Implementation.
- **Required Decisions:** Formal owner approval across all critical-path `OQ-*` items (`OQ-20`).
- **Dependencies:** Phases 01–27 complete.
- **Expected Deliverables:** [OWNER_ARCHITECTURE_REVIEW.md](../OWNER_ARCHITECTURE_REVIEW.md) (Phase 28 Gate review & approval checklist) and signed-off `DECISION_LOG.md`; Milestone 1 implementation backlog authorized.
- **Completion Criteria:** **Only upon owner approval here does coding of LUNA begin.**

---

## Related Documentation

- [DEVELOPMENT_ROADMAP.md](./DEVELOPMENT_ROADMAP.md) — Master 28-phase overview.
- [PHASES_01_TO_10_FOUNDATION_AI_VOICE.md](./PHASES_01_TO_10_FOUNDATION_AI_VOICE.md) — Phases 1–10.
- [PHASES_11_TO_20_VISION_OS_MEMORY.md](./PHASES_11_TO_20_VISION_OS_MEMORY.md) — Phases 11–20.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Critical blockers before Phase 28 sign-off.
