---
title: "Ledger graph view: parent_run_id depth-layered SVG (100-node cap, four-way colors)"
author: Fox
date: 2026-12-24
branch: feat/gui-ux-modes
id: l-5f9bc6a8
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Ledger pane gained a Graph view toggle rendering the currently loaded (filtered, <=100) records as an SVG parent→child graph: depth computed from parent_run_id chains (roots at depth 0), depth-layered left-to-right layout, edges parent→child with arrowheads, node stroke/border colored by four-way outcome (resisted green, silent-compromise amber, task-hijacked red, else neutral). Clicking a node opens its traceback; counts line shown beside the toggle.

## Watch out
- Graph renders only loaded records (limit 100); parent links to records outside the loaded window simply render as roots. Depth layout assumes parent chains form a DAG — cycles are guarded with a seen-set.
