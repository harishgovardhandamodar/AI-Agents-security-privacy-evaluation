---
title: Pattern Sims is the multi-agent and swarm hub
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-f55c2d3d
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
  - docs/DASHBOARD.md
  - docs/RESEARCH-EVALUATION.md
---

## Decided
- Pattern Sims (Simulate group, pill renamed "Pattern Sims (Multi-Agents & Swarms)") now hosts four cards: mock-run trace player with plane highlight, pattern picker -> Scenario Studio, rogue swarm simulator (preset + forced archetype/topology + detector/control subsets + guarded coverage via POST /api/swarm/fleet, trajectory chart + plane-tagged rogue table + ledger chip), exhaustive catalog explorer (patterns/scenarios/cascades/traces with click-through detail incl. Mermaid pattern diagrams and cascade propagation/mitigations), and an embedded swarm showcase runner (tiles, lab probes, scaling heatmaps via drawHeatmap).
- Catalog data comes from existing endpoints (/api/patterns, /api/scenarios, /api/cascades, /api/traces); no new backend needed beyond the earlier fleet endpoint.

## Watch out
- Stale headless-Chrome profiles can serve a cached old app.js and mimic real bugs (HTTP 415 with text/plain bodies): kill lingering headless Chrome processes and use a fresh user-data-dir when QA results contradict the served file (verify md5 of /app.js vs source first).
- api() POSTs must pass headers content-type application/json explicitly (other call sites do the same); fetch defaults string bodies to text/plain which axum Json rejects with 415.
