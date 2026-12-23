---
title: Swarm Lab mirrors sibling Guardrail Lab flow
author: Fox
date: 2026-12-23
branch: feat/swarm-lab
id: l-3dc9288c
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - docs/DASHBOARD.md
---

## Decided
- New Swarm Lab pane (Swarms group, tab-swarmlab) in crates/dashboard/static/app.js mirrors the sibling AI-Agents-Patterns Guardrail Lab: free-text idea -> deterministic keyword analysis (signals, risk 0-100 weighted, tier) that pre-fills topology/archetype/detectors/controls, catalog seeding (pattern/scenario selects with keyword heuristics), live topology diagram, coverage sweep over POST /api/swarm/fleet with paired seeds, detection/early curve, results table, cov90 verdict, ledger-batch jump, and a localStorage collection (save/load/delete/export JSON) like the sibling collection rail.
- Analysis heuristics are deliberately transparent keyword rules (slSignals/slGuessArchetype/slGuessTopology), not an LLM call, because the sibling lab's in-browser rule engine is auditable and reproducible; suggestions stay editable in the form.

## Watch out
- cov90==100% must be worded as only-full-coverage, not saturates at 100% — the verdict branch now distinguishes c90<1 from c90==1.
- psFillAgentSelect now fills both ps-agent and sl-agent selects; adding another agent select means adding it there or it stays empty.
