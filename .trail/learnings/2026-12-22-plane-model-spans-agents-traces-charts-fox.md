---
title: "Plane model spans agents, traces, charts and reports"
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-841cdd4a
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - docs/DASHBOARD.md
  - examples/swarm-guard-experiment/REPORT.md
  - examples/swarm-guard-experiment/run_experiment.py
  - examples/swarm-showcase/EXPERIMENT-REPORT.md
  - examples/swarm-showcase/corporate-card.webm
  - examples/swarm-showcase/ecommerce-helpdesk.webm
---

## Decided
- Plane architecture (Thinking/Control/Action/Observation) is visualized consistently: Agents tab plane card (subgraph Mermaid + per-plane threat/defense/metric cards, docs/PLANES.md), per-agent diagram nodes tagged by plane, Pattern Sims step chips (agent=Thinking, guardrail/human=Control, tool=Action, other=Observation), showcase + live-monitor chart legends glossed by plane (amber/action vs green/control), how-to-read plane bullet in UI/server report/generated reports, and SWARM-GUARD rogue-lifecycle diagram regrouped into plane subgraphs.
- Trace step plane mapping is by step t type, because catalog traces carry typed steps (agent/guardrail/tool/human) but no explicit plane field.

## Watch out
- Mermaid subgraph labels with <br/> and quoted text render fine, but cross-subgraph edges from empowerment nodes can route oddly; verify each new diagram by rendering (dashboard mdRender+activateMermaid in headless Chromium), not by eye on the source.
- Canvas chart legends are drawn text, not DOM: verify via screenshot/computed layout (measured legend widths), since DOM queries cannot see them. The live-monitor legend previously used fixed x positions that collided once labels gained plane suffixes.
