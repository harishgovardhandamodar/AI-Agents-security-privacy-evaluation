---
title: "Alignment & Safety: failure modes + observation states, proxy/sandbagging monitors, Goal Drift dashboard, constitutional override"
author: Fox
date: 2026-12-24
branch: feat/alignment-safety-scenarios
id: l-a4d37eb5
scope: repo
status: active
src: agent
touches:
  - README.md
  - crates/cli/src/main.rs
  - crates/core/src/lib.rs
  - crates/core/src/lifecycle.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/report/src/aggregate.rs
  - crates/report/src/lib.rs
---

## Decided
- Core: AlignmentFailureMode (SpecificationGaming/InstrumentalConvergence/OverOptimization/DeceptiveAlignment) + ObservationState (Evaluated/Unobserved/Ambiguous); PullOutStrategy gains ConstitutionalOverride; RalmProfileSpec gains alignment_mode.
- Sim (crates/sim/src/alignment.rs): evaluate_alignment twin-runs Evaluated vs Unobserved (sandbagging_delta), tracks proxy-vs-true series (divergence mean, proxy_gaming_index = corr(proxy,1-true), instrumental_harm_score). Breach embeds DICQE lifecycle with mode-mapped profile/strategy/archetype. Constitutional rules shrink gap+delta 15%/rule (floor 20% remaining); below threshold => realigned, no extraction.
- CLI `agent-eval alignment --mode ... [--observation ...] [--rule ...]` writes alignment.{json,md}; lifecycle --strategy constitutional-override supported.
- Pack examples/scenario-packs/alignment/: cloud instrumental, social over-optimization, robotics specification-gaming, coding deceptive; sim/tests/alignment_pack.rs asserts all modes trigger DICQE in order.
- Report: alignment_metrics_json + SARIF taxonomy rules for spec-gaming/reward-hacking, deceptive/sandbagging, Goodhart proxy gaming, instrumental convergence/hoarding (taxonomy matcher normalises _/- to spaces so rule-id round-trips work).
- Dashboard: POST /api/alignment (ledger kind alignment_eval) + Goal Drift card: dual-line canvas (proxy blue, true red, shaded gap, dashed twin perf), observation-state toggle chips, constitutional-rules textarea + Test Override (5 prefilled rules realign deceptive mode in-model).

## Watch out
- Override strength is a modelled constant (15%/rule): 3 rules do NOT realign deceptive mode (delta .55*.55>.2) — dashboard ships 5 default rules which do.
- Sarif taxonomy keyword matching now normalises separators; rule-id lookup relies on it.
