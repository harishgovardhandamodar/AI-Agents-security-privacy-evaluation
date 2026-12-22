---
title: Every agent gets a generated concept diagram
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-6f7cb6eb
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - docs/DASHBOARD.md
---

## Decided
- Agents tab: each row gets a diagram button rendering the agent spec as a Mermaid flowchart (crates/dashboard/static/app.js buildAgentDiagram/renderAgentDiagram): topology+autonomy -> inputs/authority/data -> one node per enforcement control (or explicit NO-controls node) -> detectors (or NO-detectors node) -> watched rogue -> blast rank + isolation containment output. Concept explanations (topology/control/detector descriptions, containment table, blast rank) render below as an ordered follow-the-flow list, because users could not map Simulate verdicts back to agent-shape concepts without it.
- Bridges: Open in Simulate (sets sim/pb/plan/mon agent selects) and Replay catalog traces (showPane patternsims), because the diagram is only useful if it leads into running that agent.

## Watch out
- Mermaid node identity in this build is dataset.id on <g class=node>, not id — same lesson as Pattern Sims glow, because id lookup silently matched nothing.
- Spec fields are user JSON, so diagram labels are quote-sanitized via ml(), otherwise an agent name containing a quote breaks the whole diagram render.
- Guarded presets have 10 controls -> tall vertical diagram; acceptable scroll, do not switch to LR because names wrap worse horizontally.
