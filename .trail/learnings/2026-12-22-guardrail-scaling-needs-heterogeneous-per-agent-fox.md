---
title: Guardrail scaling needs heterogeneous per-agent profiles
author: Fox
date: 2026-12-22
branch: feat/ui-ux-storytelling-assessment
id: l-84524905
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/tests/integration.rs
  - crates/sim/src/lib.rs
  - crates/sim/src/swarm.rs
  - docs/RESEARCH-EVALUATION.md
  - examples/swarm-showcase/corporate-card.webm
  - examples/swarm-showcase/ecommerce-helpdesk.webm
  - examples/swarm-showcase/generate_artifacts.py
---

## Decided
- Swarm sim supports heterogeneous fleets via run_swarm_fleet_full(exp, input, profiles): per-slot AgentProfile {controls, detectors, containment} resolved in simulate_fleet; homogeneous run_swarm stays the len==1 special case (all-guarded fleet == homogeneous outcome, invariant-tested). Detection and quarantine use the SLOT's profile (detect_p_opts / response_ticks_for); spread still uses the experiment-level containment (documented approximation).
- The showcase scaling sweep (POST /api/swarm/showcase with scaling:true) grids fleet sizes 10/30/60/120 x guarded coverage 0/25/50/75/100% with seeded slot assignment (from_parts([seed, scenario, size, cov_bp, rep, 99])), randomized thresholds/inject per replicate. Response per scenario: scaling.{sizes,coverages,replicates,grid[]}; report adds the matrix + diminishing-returns verdict; ledger child outcomes carry scaling_cells + detection_full_coverage_60.
- UI renders the grid as a heatmap (HSL red->green by detection %) with a plain-language diminishing-returns sentence; generate_artifacts.py appends scaling tables + heatmap PNGs under the same appendix marker (previous report preserved).

## Watch out
- Coverage assignment must be seeded-shuffled, never first-N slots: rogues occupy early slots, so first-N assignment would confound coverage with rogue placement.
- At 0% coverage detection is 0% BY CONSTRUCTION (no detectors anywhere) — the interesting cells are 25-75%, where herd effects and rogue placement dominate; small replicate counts make those cells noisy (visible non-monotonicity is honest variance, not a bug).
