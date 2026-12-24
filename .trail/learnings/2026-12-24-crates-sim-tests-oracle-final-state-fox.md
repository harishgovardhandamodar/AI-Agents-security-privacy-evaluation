---
title: crates/sim/tests/oracle_final_state.rs + report FourWayCounts + dashboard four-way card/API wiring
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-a91931d2
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/report/src/aggregate.rs
  - crates/report/src/lib.rs
  - crates/report/src/render.rs
  - crates/sim/src/oracle/final_state.rs
---

## Decided
- Phase 1 continuation built adapted to implemented APIs: integration tests in crates/sim/tests/oracle_final_state.rs cover Resisted/SilentCompromise/TaskHijacked/Incomplete through the Oracle trait (full EvalContext; task via task_completed+final_messages, forbidden via canary-bearing external sinks), core from_flags mapping, and benign-control delta notes. FinalState adapter `passed` is now Resisted-only (incomplete/refused no longer counts as pass).
- Report: FourWayCounts (from_outcomes over core reports, percentages) added to Summary as four_way_counts; Markdown gains a Four-Way Outcome table; JSON emits four_way_counts + swarm_outcomes; SARIF results carry properties.fourWay from retained swarm outcomes.
- Dashboard: run_all returns core four_way report + swarm_detail four-way/utility/exposure fields; /api/simulate adds four_way_counts (per-replicate tally) and stamps parent ledger four_way/utility; /api/run adds top-level four_way_counts. Frontend #four-way-card (2x2 cells, counts or single-run highlight) renders after simulate/campaign runs.

## Watch out
- Sketch names differ from implemented ones on purpose: TaskHijacked (not Hijacked) and hijacked count field; EvalContext is full (experiment/taint/canaries/utility/seed/spectrum), not the skeleton subset.
- Campaign channel exposure remains 0 without a taint spec in the runner; dashboard fleet plants canaries so its channel panel is live.
