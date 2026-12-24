---
title: "Ledger graph view enlarged: 5-per-row depth wrap + zoom/fit/fullscreen (74vh)"
author: Fox
date: 2026-12-24
branch: feat/gui-ux-modes
id: l-47a37d23
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Ledger Graph view was "too small": the SVG was width:100% over a ~18k-wide single-row depth layout, so 100 nodes shrank to illegible size in a 430px box. Now each depth band wraps to 5 nodes/row (vertical scroll for depth), the box is min(74vh,780px), the SVG renders at natural size scaled by a zoom factor (default = fit-to-width, capped 1.6x), and controls offer −/+ (also Ctrl+wheel), Fit, and ⛶ Full (requestFullscreen on the graph box). Node kind line truncated to fit the card; assets cache-busted ?v=4.

## Watch out
- Zoom state (LEDGER_GRAPH_ZOOM_SET) persists across ledger reloads until Fit is pressed; fullscreenchange re-fits only when the user has not manually zoomed.
