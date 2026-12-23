---
title: Swarm graph is interactive 3D canvas with controls
author: Fox
date: 2026-12-23
branch: feat/swarm-lab
id: l-e59a807b
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/styles.css
---

## Decided
- renderSwarmGraph (static/app.js) is now a canvas 3D renderer (swarmLayout3D + swarmProject + drawSwarm3D + RAF loop) used by both Swarm Lab and Pattern Sims rogue simulator: topology-native 3D layouts (peer ring in XZ, chain along X, supervisor hub above worker grid, 4-ary tree layers in Y, blackboard hubs center + leaf ring, single-agent hero + satellite ring with self-loop), perspective projection with depth-sorted edges/nodes, degree-scaled radii, seed glow, animated dashed hot edges oriented seed->neighbor.
- Controls per graph: auto-rotate toggle (on by default, pauses while dragging), zoom +/- and mouse-wheel zoom around pointer, Fit, Top-down/3D toggle (polar pi/2 = face-on for XZ rings), Labels toggle. Drag rotates azimuth/polar (clamped 0.12..1.57); click without drag hit-tests projected nodes and opens the node overlay; focus ring drawn in canvas from NODE_OVERLAY_CTX.
- Top-down for XZ-plane layouts is polar=pi/2 (face-on), not near-zero polar (edge-on lens) — verified by screenshot.

## Watch out
- Canvas graphs have no DOM nodes: verify via projected coordinates (SWARM_GRAPHS[wrap].proj), view state changes (az/dist/pol), and screenshots — DOM queries for circles will always find none.
- The animation loop must be sequence-guarded (g.seq) and cancelled on re-render, otherwise stale loops draw over new graphs.
- Node-overlay focus highlighting now lives in canvas draw (focusIdx ring), while the old SVG circle focus classes are inert no-ops.
