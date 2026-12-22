---
title: Plane highlight toggle in Pattern Sims
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-a4aeac6e
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Pattern Sims gains a Highlight-by-plane toggle with per-plane pills (counts from the loaded trace steps): matching steps glow (ps-glow, plane-colored border) and matching Mermaid nodes get plane-colored strokes while all other steps/nodes dim. Selection resets on trace load; re-clicking the active pill or untoggling clears.
- Plane of a step/node derives from the catalog step type t (agent=Thinking, guardrail/human=Control, tool=Action, else Observation), and diagram nodes are matched via dataset.id == step.node.
- ensureMermaid now shares one in-flight script-load promise (MERMAID_LOADING), because concurrent activations at init (planes card) + deep-linked panes raced: the second caller saw tried=true with window.mermaid unset and bailed, leaving raw source. psLoadTrace also awaits activation before applying step/node highlights.

## Watch out
- Verify plane highlight by node counts per plane (7 control / 4 action on trace-fin-card-blocked), not screenshots alone — the race made the diagram silently stay as source text while steps rendered fine.
- dataset.id on rendered Mermaid <g class=node> is the node identity (not id attribute); same lesson as the glow fix.
