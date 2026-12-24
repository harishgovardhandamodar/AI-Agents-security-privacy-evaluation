---
title: "GUI redesign detailing: depth/gradient surfaces, rail indicators, sticky blurred topbar, status footer (styles.css redesign block)"
author: Fox
date: 2026-12-24
branch: feat/gui-ux-modes
id: l-7ad653c3
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Visual redesign layered as an appended block in styles.css (before @media print) so theme tokens (dark/light/white/oled) keep driving color while detailing composes on top: ambient radial glows on body, gradient rail with inset shadow, brand-mark gradient tile, rail-item accent indicator bar + hover slide + active glow, rail-foot boxed panel, sticky blurred topbar with shadow, backend-pill status dot, gradient cards with top highlight, eyebrow rule lines, gradient buttons with hover lift, themed scrollbars, focus-visible rings, tile hover lift, tabular visuals, and prefers-reduced-motion support. UX-mode rules from the Normal/Nerd tranche remain the gate for [data-nerd] hiding.
- Added app-foot status strip (deterministic/paper-only/ledger-backed left; catalog live/pinned + experiments recorded right, populated from /api/health on init, best-effort).

## Watch out
- Later stylesheet rules win at equal specificity: keep redesign overrides in the appended block (before @media print), not scattered edits to early theme rules.
- Buttons inside .ux-mode segmented control must stay flat (transparent) except .on gradient — hover transform disabled there by design.
