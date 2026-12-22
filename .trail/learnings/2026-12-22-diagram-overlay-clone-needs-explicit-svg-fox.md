---
title: Diagram overlay clone needs explicit SVG pixel size
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-76f74add
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Clicking any rendered Mermaid chart opens a fullscreen overlay (#diagram-overlay in crates/dashboard/static/app.js) with the SVG cloned at explicit pixel size from its measured bbox, fit/100%/+/wheel zoom around the pointer, drag pan, and Esc/Close to exit. Applies to every .mermaid container (research, design, radar, agents, pattern sims, showcase).
- The click match must handle the Mermaid svg root itself carrying class="mermaid" (m.tagName === "svg" ? m : m.querySelector("svg")), because querySelector("svg") on the root finds no descendant and the click silently did nothing.

## Watch out
- Cloned Mermaid SVGs carry width="100%": inside a shrink-wrapped stage they collapse to 0x0 invisible. Pin width/height attributes + style from getBBox() before measuring fit, otherwise the overlay opens empty.
- Verify overlay fixes with computed geometry (clone bounding rect > 0, transform changes on pan/zoom), not just DOM presence — the 0x0 failure passed every presence check.
