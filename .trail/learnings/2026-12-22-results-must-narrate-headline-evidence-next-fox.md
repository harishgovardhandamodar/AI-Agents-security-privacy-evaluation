---
title: "Results must narrate: headline, evidence, next action"
author: Fox
date: 2026-12-22
branch: feat/ui-ux-storytelling-assessment
id: l-619374e5
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
---

## Decided
- Every result surface leads with a story card (headline verdict in plain language + evidence sentence + next-action buttons deep-linking tabs), generated client-side from the run payload: sim (weakest layers + cascade walk + swarm line), compare (leader + whether paired CI excludes zero), sensitivity (load-bearing + margin/tie), campaign (weakest dimension), playbook (worst cell + most-broken layer), A2A (funnel + FP cost), consumption one-liner, monitor completion sentence.
- The guided journey (Agents tab) tracks five steps in localStorage ui-journey, marked only by actual successful runs (agent load, simulate, compare/sensitivity, playbook, ledger/A2A verify). Posture chips + agent-open drill-down keep cross-tab continuity.
- Silent coercion is a correctness bug in a research tool: num()/simThresholds() now mark invalid inputs visibly instead of clamping/dropping them, run buttons disable in-flight (success AND error paths), and api() has a 600s AbortController timeout.

## Watch out
- Canvas ids must stay unique page-wide (sim-swarm collision bug): dynamically created canvases (sim-gauge/sim-blast/sim-spark) need aria labels via single-quoted attrs inside double-quoted template strings — mismatched quotes break the whole script silently at parse time.
- Story helpers consume existing payload fields (guardrail_detail, swarm_detail, by_scenario/by_cascade, paired stats); if backend shapes change, stories degrade to empty strings rather than errors — check screenshots after payload changes.
