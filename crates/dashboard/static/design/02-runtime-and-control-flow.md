# 02 — Runtime & Control Flow

> How each request moves through the dashboard backend. All simulation math
> is synchronous, seeded, and local; only the LLM proxy touches the network.

## Simulate (one agent × one scenario)

```mermaid
flowchart LR
    UI[Simulate tab] -->|POST /api/simulate\nagent_id + scenario_id| RESOLVE[resolve spec\n+ resolve scenario]
    RESOLVE --> EXP[Experiment]
    EXP --> G[guardrail oracle\n5 layers]
    EXP --> C[cascade spread\nblast ladder]
    EXP --> S[swarm sim\nticks + detectors]
    G --> MERGE[worst-case merge\nfail if any fails]
    C --> MERGE
    S --> MERGE
    MERGE --> UI
```

## Monitor stream (SSE)

One trajectory is computed up front (exact prefix of the batch sim), then
replayed as events — the stream can never disagree with the batch result.

```mermaid
stateDiagram-v2
    [*] --> agent: agent event
    agent --> tick: tick 0..N
    tick --> tick: next tick + sleep(pace)
    tick --> tick: new_detections logged
    tick --> done: trajectory end
    done --> [*]: verdict + score + SLA
```

Endpoints: `agent` → `tick`* → `done`. The UI plots `compromised_total`
vs `detected_so_far` on canvas as events arrive.

## Campaign (bounded combinatorial run)

```mermaid
flowchart LR
    REQ[POST /api/run\nsample ≤ 2000] --> DIMS[default CampaignDims\nall scenarios × axes]
    DIMS --> EXPAND[expand: sampled/pairwise\nseeded shuffle]
    EXPAND --> RUN[run_campaign\n3 engines per cell]
    RUN --> AGG[aggregate\nby_dimension + worst cells]
    AGG --> JSON[report JSON]
```

Exhaustive is refused unless the product fits the cap (`--sample`);
`pairwise` is a seeded-sample core with dedup (documented approximation,
see `crates/matrix/src/expand.rs`).

## LLM failover

```mermaid
sequenceDiagram
    participant UI as Model tab
    participant D as dashboard
    participant A as axiom
    participant F as fox-services
    UI->>D: POST /api/llm/chat (optional pin)
    D->>A: POST /v1/chat/completions
    alt axiom reachable
        A-->>D: reply
    else timeout / unreachable
        D->>F: POST /v1/chat/completions
        F-->>D: reply
    end
    D-->>UI: {backend, model, reply} or {fallback:true}
    Note over D,UI: both down ⇒ deterministic guardrail checklist
```

Primary order comes from `LLM_PRIMARY` (`axiom` default); empty URLs drop
out; a `backend` field or `X-Fox-Backend` header pins one backend first.
