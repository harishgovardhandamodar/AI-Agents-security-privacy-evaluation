---
title: "Swarm graph layout: BFS grid beats force-directed here"
author: Fox
date: 2026-12-23
branch: feat/swarm-lab
id: l-a6fefcbe
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/styles.css
---

## Decided
- renderSwarmGraph (static/app.js) layouts: serpentine grid for chains/supervisor workers, BFS layers for hierarchies, and BFS-ordered serpentine grid for mesh topologies (peer/blackboard/gateway/human-gated) starting from the highest-degree node so neighbors cluster and edges stay short. Node radius scales with degree and with actual spacing; hot (seed-touching) edges are bowed paths with animated dashes; non-hot edges faint straight lines.
- Force-directed (Fruchterman-Reingold) was tried and removed: normalized-step iterations fling ring-initialized nodes to the walls and freeze there under fast cooling, leaving an empty interior — verified by screenshot, not by DOM counts (circles all existed).

## Watch out
- SVG built via string concatenation: unclosed <circle> tags nest subsequent nodes inside the first (parent=circle, bbox 0) — always self-close and verify with getBoundingClientRect/parent checks in headless QA.
- Hub labels by degree>=maxDeg still label many nodes in regular meshes; keep label condition narrow (seeds/neighbors/supervisor only) to avoid label collisions at 120 nodes.
