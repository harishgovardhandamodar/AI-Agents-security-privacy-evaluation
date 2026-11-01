# 05 — Matrix & Reporting

> How the combinatorial space is tamed and what the numbers mean.

## Strategies

```mermaid
flowchart TD
    FULL[full product\n≈ 9.4e10 cells] --> Q{strategy?}
    Q -->|exhaustive| CAP{product ≤ cap?}
    CAP -->|yes| ALL[run all]
    CAP -->|no| REFUSE[refuse loudly]
    Q -->|sampled| SHUF[seeded shuffle\nfirst N + dedup]
    Q -->|pairwise| CORE[seeded core ≤ 256\n+ dedup]
    ALL --> OUT[outcomes]
    SHUF --> OUT
    CORE --> OUT
```

Same seed + same config ⇒ byte-identical JSON (verified by e2e tests).

## Worst-case merge

Per cell, the three engines each produce a `SimOutcome`; the merged row
**fails if any engine fails** and takes the **minimum score**. Losses add.
This is deliberately pessimistic: one broken layer is a finding, not a
footnote.

## Aggregation

```mermaid
flowchart LR
    ROWS[outcome rows] --> GROUP[group by\ndim × value]
    GROUP --> STATS[pass rate · mean score]
    ROWS --> WORST[top-10 by\nexpected loss]
    ROWS --> SLA[SLA breach rate]
    STATS --> MD[report.md]
    WORST --> MD
    SLA --> MD
    ROWS --> JSON[report.json]
    MD --> HTML[report.html\nsingle-file, offline]
```

`by_dimension` covers topology, autonomy, blast, isolation, cascade,
severity, **domain**, **scenario**, archetype. The lowest pass-rate value
in a dimension is the control to fix first — the same "load-bearing"
reading the sibling bench gets from its mutation sweep (`adversary.js`).

## Coverage

`Coverage` counts hits per (dim, value); `cell_coverage()` reports the
fraction of tracked cells exercised. Scenario + domain cells make "all 54
scenarios × all 26 domains swept" a measured property of the run.
