---
title: "GUI Normal/Nerd UX modes: data-nerd hiding + subtab filtering + foxdash-ux-mode persistence"
author: Fox
date: 2026-12-24
branch: feat/gui-ux-modes
id: l-50fe7168
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Dashboard GUI redesigned around two explicit modes toggled in the rail foot (Normal/Nerd segmented buttons, persisted foxdash-ux-mode, #pane?ux=nerd deep-link override, default Normal for fresh profiles). Normal hides [data-nerd] advanced surfaces via CSS (spectrum selector, architecture rail item, threshold/replicate inputs, counterfactual + probe cards, ledger provenance filters) and filters advanced subtab pills (Pattern Sim, Planner, Consumption, Design docs, Swarm Lab, Model & backends) in showPane; guided .ux-normal-only hints show instead (e.g. Simulate 1-2-3 steps). Nerd shows everything including raw controls.
- Deep-linked nerd panes still resolve in Normal mode (filter only affects pill lists, not showPane targets).

## Watch out
- ps-* ids collide with Pattern Sims namespace (studio-search/studio-agent renamed to avoid duplicate IDs — getElementById returns the first match silently).
- Spectrum (eval level) and appearance remain separate controls below the UX toggle; do not relabel either as "theme" (see rail-foot labels learning).
