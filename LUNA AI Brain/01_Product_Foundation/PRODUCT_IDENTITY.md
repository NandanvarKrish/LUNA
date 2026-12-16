# PRODUCT IDENTITY

> **Decision Status:** `UNDECIDED` (Requires Project Owner Selection)  
> **Note:** An initial recommendation favored **AI Operating Layer** as the starting product with **AI-Native Computing Environment** as a possible long-term direction (`PROPOSED`), but the project owner has **not** finalized this choice. All three options are preserved objectively below.

---

## 1. The Core Identity Question

What *is* LUNA to the user and to the operating system? While LUNA's technical requirements (desktop app, local-first AI, voice-first, action-capable) are `CONFIRMED`, its **product category and interaction paradigm** remain `UNDECIDED` across three distinct options:

1. **AI Assistant**
2. **AI Operating Layer**
3. **AI-Native Computing Environment**

Choosing the product identity directly shapes UI/UX chrome, OS integration depth, onboarding complexity, failure tolerance, and MVP scope.

---

## 2. Detailed Comparison of the Three Candidate Identities

### Option A: AI Assistant

- **Concept:** A focused, voice-first and chat-capable desktop companion app that lives alongside existing OS apps (menu bar / tray, spotlight-style palette, companion window). Users summon LUNA to answer questions, search files, summarize screens, manage media/tasks, and run explicit tools or automations.
- **Mental Model:** *"A highly capable, local smart colleague on my desktop."*
- **Strengths:**
  - Lowest architectural and UX risk; familiar mental model for users.
  - Fastest path to a polished, reliable MVP on macOS.
  - Clean separation between LUNA and OS stability—if LUNA closes, the user's workflow is unaffected.
- **Weaknesses / Trade-offs:**
  - Can feel "bolted on" rather than deeply woven into daily computing.
  - Higher risk of reverting to a passive chat interface if action/automation hooks are under-emphasized.
  - Harder to differentiate in a crowded desktop AI assistant market.

### Option B: AI Operating Layer (`PROPOSED` Starting Direction)

- **Concept:** A cross-cutting intelligence, orchestration, context, and permission layer sitting *between* the user and the operating system's apps, files, screen, and web tools. Rather than replacing the OS or acting as a single chat window, LUNA provides unified intent routing, shared memory/knowledge, OS-level automation, voice/visual overlays, and a capability broker across all workflows.
- **Mental Model:** *"An intelligent orchestration layer over my existing OS (macOS / Windows / Linux)."*
- **Strengths:**
  - Captures LUNA's differentiating value—combining voice, vision, memory, automation, and computer control—without rebuilding an OS or window manager.
  - Preserves compatibility with every app the user already relies on.
  - Naturally scales into plugins, background triggers, and cross-app workflows.
- **Weaknesses / Trade-offs:**
  - Requires rock-solid permission governance, sandboxing, and OS-specific adapters (Accessibility, D-Bus, UIA).
  - Higher engineering complexity than a standalone assistant window.
  - Demands very low latency and unobtrusive UX so it feels ambient rather than intrusive.

### Option C: AI-Native Computing Environment (`FUTURE` / Long-Term Possibility)

- **Concept:** A unified desktop workspace where applications, documents, communications, and automations are natively organized around user intent and dynamic AI-composed interfaces rather than traditional isolated app windows and file trees.
- **Mental Model:** *"A new computing workspace where intent is the primary interface, not folders and menus."*
- **Strengths:**
  - Maximum long-term differentiation and paradigm-shifting UX potential.
  - Eliminates repetitive context-switching between disconnected apps.
- **Weaknesses / Trade-offs:**
  - Extremely high engineering, UX, and ecosystem cost; risks building a custom shell that fights native OS conventions.
  - Unsuited for an initial MVP on a 16 GB laptop without first proving reliability of the underlying AI, voice, memory, and control engines.
  - Users still depend on legacy native apps (IDEs, browsers, games, creative tools) that cannot be replaced inside LUNA.

---

## 3. Side-by-Side Trade-Off Matrix

| Criterion | Option A: AI Assistant | Option B: AI Operating Layer | Option C: AI-Native Environment |
|---|---|---|---|
| **MVP Feasibility** | High | Medium-High | Low |
| **OS Integration Depth** | Shallow–Moderate | Deep (Accessibility, IPC, triggers) | Very Deep (Workspace/Shell level) |
| **UX Paradigm Shift** | Incremental | Meaningful | Radical |
| **16 GB RAM Fit** | High (on-demand models) | Moderate–High (strict lifecycle mgmt) | Challenging (heavy persistent UI + models) |
| **Risk of "Just a Chatbot"** | High if under-scoped | Low | Very Low |
| **User Adoption Friction** | Very Low | Low–Moderate | High |
| **Compatibility with Existing Apps** | High | High | Partial unless acting as host layer |

---

## 4. Relationship Between the Options (Evolutionary Path)

The three identities need not be mutually exclusive over a multi-year timeline:

```text
[AI Assistant Core]  --->  [AI Operating Layer]  --->  [AI-Native Computing Environment]
 (Voice, Chat, Tools)      (Cross-app Context,          (Intent-driven Workspace &
                            Automation, Permissions)     Dynamic Composed Interfaces)
```

- Starting with **Option A** risks under-building the subsystem abstractions needed for OS-wide orchestration.
- Starting with **Option B** (`PROPOSED`) builds the clean subsystem boundaries (Permission Broker, Tool Engine, Context/Memory Bus, Voice/Vision Pipeline) from day one while keeping LUNA compatible with standard desktop workflows.
- **Option C** can remain an optional long-term horizon once Option B's engines are proven.

---

## 5. Decision Needed from Project Owner

See `OQ-01` in [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md):
- Should v1 officially target **AI Assistant**, **AI Operating Layer**, or a scoped hybrid?
- Should **AI-Native Computing Environment** remain explicitly deferred to `FUTURE`?

---

## 6. Related Documentation

- [PRODUCT_VISION.md](./PRODUCT_VISION.md) — High-level mission and value proposition.
- [PRODUCT_PHILOSOPHY_AND_PRINCIPLES.md](./PRODUCT_PHILOSOPHY_AND_PRINCIPLES.md) — Invariants that hold regardless of chosen identity.
- [DESKTOP_UX_AND_INTERACTION_MODES.md](../13_UI_UX/DESKTOP_UX_AND_INTERACTION_MODES.md) — How each identity affects desktop UI patterns.
- [SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md) — Subsystem architecture designed to support evolution across tiers.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — Formal tracking of `OQ-01`.
- [DECISION_LOG.md](../19_Decisions_and_Planning/DECISION_LOG.md) — `DEC-002` status record.
