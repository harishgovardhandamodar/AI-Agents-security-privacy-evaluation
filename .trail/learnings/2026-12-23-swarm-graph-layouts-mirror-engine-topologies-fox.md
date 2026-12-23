---
title: Swarm graph layouts mirror engine topologies
author: Fox
date: 2026-12-23
branch: feat/swarm-lab
id: l-e7772169
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/sim/src/swarm.rs
---

## Decided
- swarmLayout in crates/dashboard/static/app.js mirrors topology_graph() shapes (crates/sim/src/swarm.rs): sequential/human-gated/single = straight chain (2-row serpentine only past 60 nodes), supervisor-workers/tool-gateway = hub node0 top-center with workers in serpentine grid below (star + leaf ring), hierarchical-fleet = 4-ary tree layers by parent index, peer-swarm = ellipse ring (engine ring i->i+1,i+2 + random shortcuts), blackboard = high-degree hubs (degree > n/2) clustered center with leaves on perimeter ring. Graph SVG carries a shape caption (shape · n · edges).
- Swarm Lab diagram + graph moved directly under the analysis block (above the config form) because the schematic was below the fold and users reported not seeing topology.

## Watch out
- Supervisor/gateway node 0 is also a seed rogue when inject >= 1 (slots 0..inject), so the hub itself can be the red seed — layout must not assume the hub is trusted; label it and let the legend speak.
- BFS-grid layout (previous iteration) is deterministic but erases topology shape; keep shape-faithful layouts even though mesh edges cross more.
