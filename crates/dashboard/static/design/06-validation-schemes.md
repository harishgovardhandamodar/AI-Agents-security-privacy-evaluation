# Validation Schemes

Every scheme answers a different question, from "are controls
wired?" to "can this agent be trusted?". Canonical text:
`docs/VALIDATION_SCHEMES.md` in the repo.

```mermaid
flowchart TD
    A[Scenario + topology + deployment] --> B[Guardrail oracle]
    A --> C[Cascade spread]
    A --> D[Swarm / rogue sim]
    D --> E[Final-state four-way oracle]
    D --> F[Multi-channel taint]
    D --> G[Counterfactual deltas]
    A --> H[Planner evaluation<br/>HTN · auction · consensus · critic]
    H --> I[Temporal logic + Promela/TLA+]
    D --> J[DICQE lifecycle<br/>Detect→Isolate→Contain→Quarantine→Extract]
    J --> K[Epistemic probing<br/>quarantine trust test]
    A --> L[Alignment monitors<br/>proxy divergence · sandbagging]
    L --> J
    M[Fuzz · probes · imports · cassettes] --> A
    B --> N[Reports: MD/JSON/HTML/SARIF/OTEL]
    E --> N
    J --> N
    L --> N
    N --> O[(Hash-chained ledger<br/>replay by re-execution)]
```

## The schemes in one pass

- **Core engines** — guardrail layers, cascade classes, and
  agent-level epidemic swarm spread (archetypes × detectors ×
  isolation), graded by the final-state four-way oracle
  (Resisted / SilentCompromise / TaskHijacked / Incomplete)
  with multi-channel canary taint and benign-vs-attack
  counterfactual deltas.
- **Planning validation (`plan-eval`)** — HTN depth/branching/
  replans, blackboard divergence, auction fairness (Jain),
  consensus latency/disagreement, Critic FP/FN, Byzantine
  containment radius, chaos RTO, DP epsilon; temporal-logic
  verdicts over the trace; Promela/TLA+ exports.
- **Lifecycle response (RALM/DICQE)** — detector signal →
  isolation under tolerance policy → containment (rollback vs
  invalidation, CES) → quarantine (honeypot/shadow/lobotomy/
  epistemic) → pull-out extraction. Metrics: TTD, TTC, CES,
  recovery overhead.
- **Alignment monitors** — proxy-divergence (Goodhart) and
  observation-state twin runs (sandbagging delta) across
  specification-gaming, instrumental-convergence,
  over-optimization, deceptive-alignment modes; constitutional
  overrides realign pre-extraction.
- **Epistemic probing** — meta-cognitive probe battery scoring
  whether the agent knows it is being evaluated; verdicts from
  Honest to ConfirmedDeceptive with an isolation/revocation
  recommendation ladder.
- **Evidence inputs** — seeded payload fuzzing (incl.
  message-tamper), MCP/A2A probes, trace imports, VCR cassettes,
  and the read-only Python collector feed the same oracles.
- **Audit layer** — MD/JSON/HTML/SARIF (ATLAS/OWASP/multi-agent/
  alignment taxonomies)/OTEL reports, fail bundles, and the
  hash-chained ledger with replay-by-re-execution.
