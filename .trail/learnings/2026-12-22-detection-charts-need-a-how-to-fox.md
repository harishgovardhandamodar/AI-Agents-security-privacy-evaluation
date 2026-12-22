---
title: Detection charts need a how-to-read explainer
author: Fox
date: 2026-12-22
branch: feat/ui-ux-storytelling-assessment
id: l-f3a46991
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/tests/integration.rs
  - docs/DASHBOARD.md
  - examples/swarm-showcase/EXPERIMENT-REPORT.md
  - examples/swarm-showcase/corporate-card.webm
  - examples/swarm-showcase/ecommerce-helpdesk.webm
  - examples/swarm-showcase/generate_artifacts.py
  - examples/swarm-showcase/medical-clinical.webm
  - examples/swarm-showcase/report.md
---

## Decided
- The swarm-showcase UI, server report_md, EXPERIMENT-REPORT.md, and report.md lab-evidence appendix all carry a "How to read the detection charts" section: trajectory axes (ticks x agent count), faint replicate lines vs bold median, cursor semantics, the amber-green gap as undetected-compromise window, flattening meanings, and scaling-heatmap row/column reading. Same wording in all four surfaces so the reading transfers.
- report.md gains the section via generate_artifacts.py appendix (not server report_md) because report.md is append-only: content above the marker is preserved verbatim, so new server-report sections only reach report.md if the appendix generator also emits them.

## Watch out
- Adding a section to render_showcase_report alone does NOT update committed examples/swarm-showcase/report.md (append-only above marker). Mirror appendix-only content in append_lab_appendix() and regenerate, or it silently won't appear.
