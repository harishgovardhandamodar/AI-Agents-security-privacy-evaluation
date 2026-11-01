# 01 — System Context

> What this suite is, who uses it, and where it sits next to
> `AI-Agents-Patterns` (port 5175). This dashboard serves on **port 5176**.

## Purpose

The evaluation suite sweeps **every combination** of agent topology ×
deployment configuration × swarm condition × isolation control × catalog
scenario (all 54 live scenarios across all 26 domains), simulates each cell
with three deterministic engines, and reports pass rates, worst cells, and
load-bearing controls. A passing synthetic run proves the *controls are
wired*, not that any agent is safe.

## Actors

- **Operator** — loads agent specs, runs simulations, watches live monitor
  streams, downloads reports.
- **Sibling catalog** (`../AI-Agents-Patterns`) — the ground truth: 107
  patterns, 54 scenarios, 191 cascades, 55 traces. Read at runtime when
  present; pinned fallback keeps the suite air-gapped.
- **Model backends** — axiom tailnet node first when reachable,
  Fox-Services next; both down ⇒ deterministic local fallback.

## Crate map

```mermaid
flowchart LR
    subgraph sibling["AI-Agents-Patterns :5175"]
        CATALOG[data/*.json\n107 patterns · 54 scenarios\n191 cascades · 55 traces]
        VENDOR[js/vendor/mermaid.min.js]
    end
    subgraph suite["agent-eval workspace"]
        CORE[core\ntaxonomy + catalog loader]
        SIM[sim\nguardrail · swarm · cascade]
        MATRIX[matrix\ncombinatorial expansion]
        REPORT[report\naggregate + render]
        CLI[cli\nagent-eval binary]
        DASH[dashboard :5176\nregistry + APIs + UI]
    end
    CATALOG --> CORE
    VENDOR -. serves diagrams .-> DASH
    CORE --> SIM
    CORE --> MATRIX
    SIM --> MATRIX
    MATRIX --> REPORT
    DASH --> SIM
    DASH --> MATRIX
    DASH --> REPORT
    CLI --> REPORT
```

## Trust boundaries

```mermaid
flowchart TB
    Browser([operator browser]) -->|same-origin fetch/SSE| DASH[dashboard :5176]
    DASH -->|read-only JSON| SIBLING[(sibling data/*.json)]
    DASH -->|server-side proxy| AXIOM(axiom :8210\ntried first)
    DASH -->|server-side proxy| FOX(fox-services :8210\nfallback)
    DASH -->|persist| STORE[(data/agents.json)]
    style AXIOM stroke-dasharray: 5 5
```

The browser never talks to model backends directly; the dashboard proxies
server-side so backend URLs stay hidden and failover is one policy in one
place (`crates/dashboard/src/backends.rs`, mirroring sibling `serve.py`).
