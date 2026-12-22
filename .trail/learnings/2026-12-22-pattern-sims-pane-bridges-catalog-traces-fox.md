---
title: Pattern Sims pane bridges catalog traces to the engine
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-487c4b29
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
  - docs/DASHBOARD.md
---

## Decided
- New Simulate-group sub-pane "Pattern Sims" (tab-patternsims) mirrors sibling AI-Agents-Patterns Live View: /api/traces list+detail player (Mermaid flow via mdRender+activateMermaid, typed steps play/step/back/reset+speed, progress bar, cumulative tokens/guardrail steps, synchronized event log by step fraction), labelled design-time catalog replay.
- Bridges both ways: Run-this-scenario-in-engine sets sim-scenario from trace.scenario_id and runs the deterministic engine; pattern picker (107 patterns) hands off to Scenario Studio by setting studio-pattern + change event.
- Lazy-load race: deep-linking #patternsims runs showPane before loadScenarioOptions finishes, so the engine bridge checked an empty SCENARIOS list. Fix: psLoadTrace awaits loadScenarioOptions() when SCENARIOS empty and also accepts sim-scenario <option> presence.

## Watch out
- Event log sync is proportional (events shown = ceil(stepFraction * events.length)) — traces carry timestamps, not step indices, so do not claim exact per-step event mapping.
- Catalog mock runs must stay labelled design-time replays; engine numbers only ever come from ledger-recorded engine runs.
