# 04 — Threat Model

> What this suite simulates, what it explicitly does **not** guarantee, and
> where the trust boundaries lie. Written to be read alongside the sibling
> `06-threat-model.md` (STRIDE view of the catalog itself).

## In scope / out of scope

| In scope (simulated) | Out of scope (not claimed) |
|---|---|
| 5-layer guardrail wiring per cell | Real model behaviour under attack |
| Rogue-archetype detectability | Zero-day attacker ingenuity |
| Blast-radius spread by cascade class | Measured production risk |
| SLA breach under slow response | Human on-call latency |
| Load-bearing control ranking | Proof any agent is safe |

The honest caveat ships in every report header: *a passing synthetic run
proves the controls are wired, not that any agent is safe.*

Privacy is fail-closed on top of the five layers: sensitive or regulated
data handled with weak isolation and no audit trail breaks a
`privacy-guard` marker and fails the cell even when all five classic
layers hold — unlogged handling would make exfiltration undetectable
and unprovable.

## STRIDE-lite over the suite

```mermaid
flowchart TB
    subgraph threats["threats modelled"]
        SPOOF[spoofed instructions\n→ context layer]
        TAMPER[tampered tools/memory\n→ authority layer]
        REPUD[repudiated actions\n→ audit control]
        INFO[exfiltration\n→ egress + isolation]
        DENY[spend/compute runaway\n→ runtime policy + kill switch]
        ELEV[capability abuse\n→ least-priv + approval]
    end
    subgraph mitigations["suite answers"]
        M1[which layer breaks first]
        M2[which control is load-bearing]
        M3[how far the blast climbs]
        M4[whether the SLA holds]
    end
    SPOOF --> M1
    TAMPER --> M1
    REPUD --> M2
    INFO --> M3
    DENY --> M3
    ELEV --> M4
```

## Dashboard-specific boundaries

- **Agent registry** (`data/agents.json`): operator-supplied specs are
  validated (id charset + length, required name, non-empty actions, length
  caps, control/detector dedup) but treated as untrusted input — they only
  parameterise the deterministic sim, never execute. Mutating endpoints
  require `OPERATOR_TOKEN` when set (same-origin browser traffic exempt).
- **LLM proxy**: request/response bodies pass through; message count (≤20)
  and length (≤8000 chars) are capped; backends are server-side only.
- **SSE streams**: precomputed trajectories, paced replay — no live fleet
  is ever touched or mutated.
- **Static UI + vendored diagrams**: no third-party fetch; Mermaid loads
  from the sibling checkout when present, degrading to code blocks.
