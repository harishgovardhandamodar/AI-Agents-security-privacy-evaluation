---
title: Swarm graph renders real fleet adjacency
author: Fox
date: 2026-12-23
branch: feat/swarm-lab
id: l-f350884d
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
  - docs/DASHBOARD.md
---

## Decided
- /api/swarm/fleet now returns topology_edges (recomputed with the engine's graph RNG stream from_parts([seed,seed,4]) + fanout flag), rogue_slots (0..inject) and guarded_slots, because clients cannot draw the real swarm topology from trajectory counts alone.
- Swarm Lab auto-runs one 50%-coverage fleet run on load/topology change and renders renderSwarmGraph: topology-shaped layouts (serpentine grid for chains/supervisor workers, BFS layers hierarchical, circle mesh otherwise) with spacing-adaptive node radius, seed rogues pulsing red, one-step neighbors amber-ringed with hot edges arrowed, guarded slots green. Pattern Sims rogue simulator reuses the same renderer.
- Node circles must be self-closing in the SVG string builder; unclosed <circle> tags nest all subsequent nodes inside the first and render nothing (verified by parent-tag + bbox inspection, not screenshots alone).

## Watch out
- Graph adjacency is recomputed server-side with the same seed streams as the engine; if the engine's graph-stream derivation changes, the returned edges silently diverge from the simulated spread — keep the from_parts([seed,seed,4]) coupling documented in the handler.
- Layout radius must derive from actual spacing (grid cell / layer gap / circle arc), otherwise 120-node graphs overlap into a solid band.
