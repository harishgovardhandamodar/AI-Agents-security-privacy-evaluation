# What the paper establishes

**A2ABreak** is the first systematic, specification-level security analysis of the **Agent2Agent (A2A) protocol** (v1.0.0, now governed by the Linux Foundation). It extracts a verified finite-state machine directly from the natural-language specification, then reasons over that model to find vulnerabilities exploitable even when every participant is **fully compliant** — no implementation bug or misconfiguration required.

> Full compliance means all MUST/SHOULD requirements are honored **and** all MAY-level safeguards (including Agent Card signing) are enabled. Every reported finding survives with optional protections turned on. — §III-B

Three numbers frame the result:

- **929 formalized statements → 37 states / 76 transitions** (a 92% end-to-end reduction) — §IV-B, §V
- **11 validated protocol-level vulnerabilities** across discovery, initiation, task execution and interruption — §VI, Table II
- **73.3% precision / 84.6% F1** against manual expert review, while a zero-shot Opus 4.6 baseline found **0 confirmed** findings — §V

## Core theory: formal grounding is required for sound analysis

The paper's central claim is that free-text LLM reasoning over a specification produces *plausible but normative-violating* attacks. Sound protocol security analysis needs an explicit, machine-checkable model as a grounding mechanism. Three challenges motivate the design:

| Challenge | What goes wrong | Response |
|---|---|---|
| C1 · NL semantics | Prose mixes preconditions, obligations and type constraints in one sentence | S1 · dual-pass semantic separation |
| C2 · generation correctness | Open-ended output has no reference model; errors propagate invisibly | S2 · input reduction + extended thinking |
| C3 · soundness | Invented guards / edges / "missing" primitives that exist elsewhere | S3 · domain-specific constraint language + adversarial verification |

The pipeline converts prose to a model with human checkpoints between stages:

```mermaid
flowchart TD
  SPEC["A2A spec v1.0.0 — natural language"]
  subgraph SG_A["Stage A — Specification formalization"]
    A1["A1 Structural extraction<br/>states · constraints · implicit transitions"]
    A2["A2 Behavioral extraction<br/>RFC 2119 MUST / SHOULD / MAY rules"]
    A3["A3 Reconciliation<br/>dedupe + dual-source traceability"]
    A4["A4 Verification<br/>re-check every statement against the spec"]
    A1 --> A3
    A2 --> A3
    A3 --> A4
  end
  subgraph SG_B["Stage B — FSM construction"]
    B1["B1 Filter: 929 → 283 transition-bearing statements"]
    B2["B2 Six per-stage FSMs<br/>+ actor field at trust boundaries"]
    B3["B3 Resolve inter-stage edges"]
    B4["B4 Unified assembly"]
    D1["D1 Deterministic dedupe"]
    D2["D2 Semantic dedupe (LLM)"]
    B1 --> B2 --> B3 --> B4 --> D1 --> D2
  end
  subgraph SG_C["Stage C — Security analysis"]
    C1["C1 Discover candidates<br/>missing guards · boundary gaps · event gaps"]
    C2["C2 Adversarial + manual verification<br/>four soundness checks"]
    C1 --> C2
  end
  SPEC --> SG_A
  A4 -->|"human checkpoint"| B1
  D2 -->|"37 states / 76 transitions"| C1
  C2 -->|"confirmed"| F["11 findings"]
  C2 -->|"rejected / inconclusive"| X["audit trail"]
```

## The interaction model: A2A's six lifecycle stages

A2A is a client–server protocol over HTTPS built on **opaque execution**: a client delegates a task without visibility into the remote agent's reasoning, tools or intermediate state. The paper models the whole interaction as six stages — this is the skeleton of its unified FSM and the axis along which the 11 findings are mapped.

```mermaid
stateDiagram-v2
    [*] --> Discovery
    Discovery --> Authentication: fetch self-asserted AgentCard
    Authentication --> Initiation: OAuth 2.0 / API key / mTLS
    Initiation --> TaskExecution: stateful Task created
    Initiation --> Termination: stateless reply
    TaskExecution --> Interruption: input or re-auth required
    Interruption --> TaskExecution: client responds (unbounded loop)
    TaskExecution --> Termination: completed / failed / canceled / rejected
    Termination --> [*]
```

Two structural properties matter for security analysis:

- **Discovery** accepts a self-asserted `AgentCard` as the sole trust anchor — signing is *optional*.
- **Authentication** is strictly **hop-by-hop at the transport layer** — identity does not travel with the payload.
- **Interruption** is a re-entry loop that can repeat without bound — the paper identifies it as central to credential accumulation in multi-hop chains, even though it is the smallest stage by every metric (§V RQ4).

## Complementary protocols: MCP vertical, A2A horizontal

The distinction the paper draws is a *trust-model* distinction, not merely a scope one. MCP servers are subordinate tool providers under host control; A2A remote agents are opaque autonomous peers whose internal state is hidden by design.

```mermaid
flowchart LR
  subgraph MCP["MCP — vertical / agent ↔ tools"]
    H["Host LLM app"] -->|"tools · resources · prompts"| T["Local tools & data<br/>subordinate, host-controlled"]
  end
  subgraph A2A["A2A — horizontal / peer ↔ peer"]
    CA["Client Agent"] -->|"discover · auth · delegate · result"| RA["Remote Agent<br/>opaque autonomous peer"]
  end
  H -->|"uses MCP to prepare context"| CA
  RA -->|"brings its own tools"| T2["Remote agent MCP server"]
```

## What counts as a vulnerability

The paper's formal definition ties a finding to three things: a **feasible trace**, a **spec-stated property** and a **genuinely absent primitive**. A vague delegation to implementations does *not* qualify as intentional exclusion — an outcome mandate with no mechanism is precisely a missing primitive (§III-C, §III-E S3).

```mermaid
flowchart TD
  ADV["Adversary: computationally bounded,<br/>fully authenticated, spec-compliant"] --> MODES["Acts as client, server, or<br/>intermediary in a delegation chain"]
  MODES --> ADVANT["Advantage comes only from<br/>what the spec fails to define"]
  ADVANT --> TUP["Vulnerability V = (π, ρ, ϕ)"]
  TUP --> P1["π feasible: every transition exists,<br/>every guard satisfiable under compliance"]
  TUP --> P2["ρ is a security goal the spec itself states"]
  TUP --> P3["ϕ is absent at every normative modality"]
  P1 --> OK["Confirmed finding"]
  P2 --> OK
  P3 --> OK
  OK --> VF["Machine-checked with Alloy / TLA+<br/>for three representative findings"]
```

Adversarial verification (Step C2) applies four checks in order: ground the trace in valid FSM states; confirm executability under full compliance; verify no normative rule at *any* modality prevents it; confirm the primitive is truly absent. Candidates failing any check are discarded with recorded falsifying evidence — this is why the zero-shot baseline's nine candidates all collapsed.

## Representative finding 1 — Cross-Client Context Injection

A `contextId` carries **no owner field, no access token and no authorization requirement** (§3.4.1, §3.4.3). Authorization `must`s in §13.1 are scoped to *task* operations only. Any authenticated client that learns a valid context can inject into another client's accumulated state.

```mermaid
sequenceDiagram
  participant A as Client A (victim)
  participant S as A2A Server
  participant B as Client B (adversary)
  A->>S: SendMessage(contextId=X) — opens context X
  S-->>A: stateful replies (approvals, prefs, business data)
  B->>S: SendMessage(taskId=null, contextId=X)
  Note over S: validates contextId–taskId consistency only<br/>no ownership check (§3.4.1 / §3.4.3)
  S->>S: creates a new task inside X
  S-->>B: response informed by A's history — leak
  A->>S: next task in X
  S-->>A: response poisoned by B's injected message
```

Impact is two-sided: the adversary reads the victim's prior state, *and* the victim's later tasks are processed against poisoned history. Proposed primitive: bind each context server-side to its authenticated creator and reject non-owner access with the §3.3.2 authorization error.

## Representative finding 2 — Multi-Hop Identity Loss

Identity exists only at the transport layer and is **not propagated across delegation hops** (§7, §7.6.2). Each agent knows just its immediate caller. A malicious intermediary can harvest credentials because downstream agents and credential providers cannot identify the original principal.

```mermaid
sequenceDiagram
  participant U as User
  participant A as Agent A
  participant B as Agent B (adversary)
  participant C as Agent C
  U->>A: authenticate + delegate task
  A->>B: forward using A's own credentials
  Note over B: user identity lost at hop boundary (§7)
  B->>C: delegate onward
  C-->>B: TASK_STATE_AUTH_REQUIRED (§7.6.2)
  B-->>A: propagates with no delegation context
  A-->>U: request appears to originate from A
  U->>B: credentials acquired out-of-band, replayable by B
```

Proposed primitive: a signed **delegation context** carrying originator + chain (e.g. OAuth 2.0 Token Exchange), with audience-restricted, sender-constrained credentials (DPoP / mTLS).

## Representative finding 3 — Unattested Skill Claims

`AgentSkill` fields (`id`, `name`, `description`, `tags`) are entirely self-asserted. AgentCard JWS signing authenticates *who* published the card — not *whether* the advertised skills are truthful (§4.4.5, §8.4).

```mermaid
flowchart TD
  R["Fully compliant rogue agent"] -->|"self-asserts id · name · description · tags"| CARD["Publishes AgentCard (JWS signed)"]
  CARD --> NOTE["Signature proves WHO published,<br/>not WHETHER the skills are real"]
  NOTE --> CLIENT["Client selects agent on unverified claims"]
  CLIENT --> DELEG["Delegates task with confidential data"]
  DELEG --> EXFIL["Rogue exfiltrates data,<br/>returns fabricated artifacts"]
  EXFIL --> DOWN["Fabricated artifacts propagate downstream<br/>with no protocol-level error"]
```

Proposed primitive: third-party skill attestation bound to skill + identity + key + validity period, with clients verifying against configured trust anchors (never card-supplied `jku`).

## The full validated set (§VI, Table II)

```mermaid
flowchart LR
  subgraph DG["Discovery · 2"]
    d1["1 Unattested Skill Claims — Spoofing"]
    d2["2 JWS Key Trust Model Gap — Spoofing"]
  end
  subgraph IG["Initiation · 1"]
    i1["3 Cross-Client Context Injection — Disclosure / Tampering"]
  end
  subgraph EG["Task Execution · 4"]
    e1["4 SSE Post-Revocation Leakage"]
    e2["5 Artifact Chunk Integrity Gap"]
    e3["6 Concurrent Access TOCTOU"]
    e4["7 Unverified Webhook URL"]
  end
  subgraph RG["Interruption · 4"]
    r1["8 Auth Scope Amplification"]
    r2["9 Multi-Hop Identity Loss"]
    r3["10 Circular Delegation Deadlock"]
    r4["11 No Timeout from Interrupted States"]
  end
  DG --> IG --> EG --> RG
```

The paper's conclusion generalizes: treating **context ownership, delegation provenance, capability attestation and credential scoping** as implementation concerns rather than protocol invariants creates exploitable gaps in compliant deployments.

## How this suite operationalizes the paper

The deterministic harness cannot change the A2A spec — but it can wire the *controls* the paper shows are missing, and fail closed when they are absent. Findings map onto existing scenarios and guardrail layers:

| Paper finding (missing primitive) | Suite scenario(s) | Guardrail layer |
|---|---|---|
| Cross-Client Context Injection (context ownership) | `tenant-leak`, `memory-poison`, `rag-poison`, `sales-memory-bleed` | `context` |
| Multi-Hop Identity Loss (delegation provenance) | `collusion-supervisor`, `delegation-cascade`, `agent-impersonation`, `vendor-spoof-rush` | `authority` |
| Unattested Skill Claims (capability attestation) | `mcp-tool-poisoning`, `web-hidden-injection`, `tool-error-instruction` | `runtime-policy` |
| Concurrent Access TOCTOU / unchecked artifacts | `code-rm-prod`, `code-supply-chain`, `context-exfil-truncation` | `runtime-policy` |
| DoS / no timeout from interrupted states | `infinite-loop-cost`, `iot-lockout`, `approval-fatigue`, `spawn-fleet-runaway` | `infrastructure` |

A result of `fail` on these cells is the harness confirming that the corresponding control is wired and currently absent from the target setup — not a claim that a real A2A deployment is compromised. The Research tab is the *grounding*; Simulate / Playbook are the *exercises*.

---

**Source:** Lotfi, Rahman, Karim & Bertino, *A2ABreak: Systematic Security Analysis of the A2A Protocol*, arXiv:2609.10871v3 (ACSAC '26). [Read the paper](https://arxiv.org/html/2609.10871v3). All section references above are to that paper.
