# Taxonomy — every axis the suite sweeps

All vocabularies are pinned to the sibling `AI-Agents-Patterns` sources so the
matrix cannot drift from the catalog it evaluates.

## Agent topologies (8)

`core::AgentTopology` — the composition shapes the catalog's 107 patterns
instantiate (blueprint builder + rogue swarm):

| Topology | Representative catalog patterns |
|---|---|
| single-agent | react, plan-and-execute |
| sequential-pipeline | sequential-pipeline, prompt-chaining |
| supervisor-workers | supervisor-workers, least-privilege |
| peer-swarm | consensus-voting, debate-teams |
| hierarchical-fleet | supervisor-workers, fan-out-caps |
| human-gated | approval-gates, dual-control |
| tool-gateway | sandbox-execution, egress-control |
| blackboard | shared-memory, audit-trail |

## Deployment configuration (9 dims)

Mirrors `BT_DIMS` (`js/bench.js`) / `DP_*` (`js/deploy.js`):

| Dim | Values |
|---|---|
| autonomy | L0–L4 |
| criticality | low, medium, high, critical |
| blast | single-request, single-agent, service, tenant, fleet, org, ecosystem |
| actions | read, write, approve, transact, publish, delete, escalate |
| dataClasses | pii, financial, health, credentials, internal-ip |
| sensitivity | public, internal, confidential, restricted |
| hosting | cloud-managed, hybrid, on-prem, serverless |
| rollout | shadow, canary, staged, big-bang |
| approvalGate | gated, ungated |

## Swarm (rogue.js)

- Archetypes (6): hijack, exfil, abuse, collude, drift, sybil (+ none for guardrail-only rows)
- Detectors (3): behaviour (σ 3.0), goal (σ 2.5), collusion (0.4)
- Controls (10): sandbox, egress, least-priv, fanout, approval, attestation,
  auto-quarantine, kill-switch, memory-scrub, audit
- SLA (6): isolate 5m, revoke 15m, snapshot 30m, scrub 60m, handoff 120m, remediate 1440m

## Isolation (6)

none → process → container → vm → sandbox-no-net → airgap, with containment
0.0 / 0.25 / 0.55 / 0.75 / 0.90 / 0.98.

## Scenario / cascade

- Severity: critical / high / medium (weights 1.0 / 0.6 / 0.3)
- Cascade class: inherent (×1.0), derived (×1.5), emergent (×2.0), cascading (×3.0)
- Domains: the catalog's 26 (`Domain::ALL`)
