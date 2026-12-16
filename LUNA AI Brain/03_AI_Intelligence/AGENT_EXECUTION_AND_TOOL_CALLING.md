# AGENT EXECUTION AND TOOL CALLING

> **Decision Status:** `PROPOSED` (Execution Loop & Tool Contracts) | `CONFIRMED` (Verification & Permission Requirements)

---

## 1. Purpose

Local 4B–9B models require disciplined scaffolding to execute multi-step desktop tasks reliably. **Agent Execution and Tool Calling** defines deterministic tool contracts, plan state transitions, retry budgets, and mandatory post-condition verification.

---

## 2. Typed Tool Contract Specification (`PROPOSED`)

Every tool exposed to the AI Intelligence Engine (built-in or plugin) must declare:
- `tool_id` (namespaced, e.g., `fs.move_files`, `os.focus_window`, `web.fetch_url`)
- `description` (clear, concise for small-context LLMs)
- `parameters_schema` (strict JSON Schema with enums, bounds, and required fields)
- `risk_tier` (`T0_READ_LOCAL`, `T1_WRITE_REVERSIBLE`, `T2_CONTROL_OR_NET`, `T3_DESTRUCTIVE_OR_PRIVILEGED`)
- `verifier_fn` (deterministic post-condition check attached to every mutating tool)
- `idempotent` (boolean indicating safe retry behavior)

---

## 3. Execution State Machine

```mermaid
stateDiagram-v2
    [*] --> Planning
    Planning --> ToolProposed: Emit schema-valid tool call
    Planning --> FinalResponse: No tool needed
    ToolProposed --> SecurityCheck: Validate args & risk tier
    SecurityCheck --> AwaitingApproval: T2/T3 or policy requires consent
    SecurityCheck --> Executing: Policy allows
    SecurityCheck --> Rejected: Policy denies
    AwaitingApproval --> Executing: User approves
    AwaitingApproval --> Cancelled: User denies / times out
    Executing --> Verifying: Tool returns result
    Verifying --> Planning: Verified / Partial / Failed observation fed back
    Rejected --> Planning: Inform LLM of refusal
    Cancelled --> FinalResponse: Report cancellation honestly
    FinalResponse --> [*]
```

---

## 4. Guardrails for 4B–9B Local Models

1. **Bounded Tool Surface per Turn:** Inject only the 8–15 relevant tools for the current intent (via intent pre-filtering) rather than stuffing 80+ tool schemas into every prompt—dramatically improving tool-call accuracy and reducing prompt tokens.
2. **Strict Schema Repair:** If the LLM outputs slightly malformed JSON, run one deterministic parser repair / structured retry before failing cleanly.
3. **Iteration & Budget Caps:** Hard limit of `max_steps = 10` and `max_wall_time` per user turn to prevent infinite tool loops.
4. **Untrusted Data Tagging:** Tool outputs from files, OCR, or web pages are wrapped as untrusted observations (`<tool_observation trust="untrusted">`) so embedded instructions cannot hijack subsequent tool calls.

---

## 5. Error Recovery & Rollback Strategy

- **Transient Tool Failures** (e.g., temporary network blip): Retry up to configured limit (`max_retries = 2`) only if `idempotent == true`.
- **Multi-Step Partial Failures:** Record completed reversible steps (e.g., file moves in undo journal) and present the user with exact status plus one-click Undo where possible.
- **Unverifiable Outcomes:** Explicitly tag `verification_status: "unverified"` so the response generator never upgrades an uncertain action into a success claim.

---

## 6. Related Documentation

- [AI_ARCHITECTURE.md](./AI_ARCHITECTURE.md) — High-level cognitive pipeline.
- [FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md](../02_Feature_Documentation/FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md) — Feature specification.
- [SECURITY_ARCHITECTURE.md](../09_Security_and_Privacy/SECURITY_ARCHITECTURE.md) — How tool calls are gated before execution.
- [AI_VOICE_AND_ACTION_VERIFICATION.md](../15_Testing_and_Quality/AI_VOICE_AND_ACTION_VERIFICATION.md) — Testing tool accuracy and anti-hallucination guarantees.
- [END_TO_END_REQUEST_LIFECYCLES.md](../10_System_Architecture/END_TO_END_REQUEST_LIFECYCLES.md) — Full cross-subsystem sequence flows.
