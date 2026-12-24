---
title: "Alignment visualization layer: ObservationStateToggle + GoalDriftChart upgrades + /api/alignment/data endpoints"
author: Fox
date: 2026-12-24
branch: feat/alignment-visualization
id: l-1691b2d9
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/sim/src/alignment.rs
  - docs/ALIGNMENT_SAFETY.md
---

## Decided
- Dashboard alignment card restructured into blueprint layout (controls column + chart column, stacks <980px): Observation State Toggle component (switch slider, eye/no-eye icon, dynamic label/subtext, pulsing Evaluation/Production dot, twin-run clear) replacing segmented chips; flipping posts /api/alignment/observation-state and re-runs.
- GoalDrift chart upgraded: per-tick divergence amber line + threshold reference, phase-transition vertical at first unobserved tick, hover tooltip (tick/proxy%/true%/divergence%/state), destructive sandbagging alert (delta vs threshold %), Avg Proxy/Avg True/Max Divergence tiles, DICQE Response Status rows driven by embedded lifecycle. DriftPoint now carries observation_state per tick.
- Backend: GET /api/alignment/data (blueprint {timeseries, metrics} payload, deterministic fresh run, default mode deceptive-alignment) and POST /api/alignment/observation-state (posted focus stored in a OnceLock Mutex, defaults next data fetch; stateless engine otherwise). Sandbagging coder preset drives the switch to Unobserved.

## Watch out
- Chart divergence threshold is drawn on the per-tick divergence series (amber), not as a score line — blueprint's ReferenceLine-on-score was semantically wrong for a divergence threshold.
- Posted observation state is process-global (single-operator dashboard); per-session state would need AppState plumbing.
