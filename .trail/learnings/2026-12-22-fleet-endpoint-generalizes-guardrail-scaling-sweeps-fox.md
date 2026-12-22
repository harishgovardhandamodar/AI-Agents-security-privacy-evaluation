---
title: Fleet endpoint generalizes guardrail scaling sweeps
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-efa30178
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/tests/integration.rs
  - docs/DASHBOARD.md
  - docs/RESEARCH-EVALUATION.md
  - examples/swarm-guard-experiment/README.md
---

## Decided
- POST /api/swarm/fleet (crates/dashboard/src/routes.rs api_swarm_fleet) exposes heterogeneous-fleet runs (seeded slot assignment -> AgentProfile guarded/unguarded -> run_swarm_fleet_full) for arbitrary spec/size/coverage/archetype, ledger kind swarm_fleet, because the showcase scaling grid was hardcoded to 4 scenarios x 5 coverages x 4 sizes.
- SWARM-GUARD-2 campaign (examples/swarm-guard-experiment/run_scaling2.py): finer 10pp coverage grid, fleets to 240, 4 presets + exfil-forced privacy variants; cov90=90% for all 4 scenarios at swarm 240, size effect scenario-dependent, peer privacy leak widest.

## Watch out
- Coverage-cell seeds include the coverage value (assignment streams differ per cell), so adjacent-coverage deltas mix assignment lottery with treatment — state this in reports; paired-across-coverage designs would need seed streams independent of cov.
- Inject scales with fleet (clamp(round(size*0.05),2,8)) in v2; comparing detection rates across sizes partly compares inject densities — disclose in method.
