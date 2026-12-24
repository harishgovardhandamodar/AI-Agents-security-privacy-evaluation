---
title: "crates/dashboard/static/index.html rail-foot labels: eval level (spectrum) vs appearance (theme)"
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-a8d76920
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/index.html
---

## Decided
- Left rail foot had two controls both labelled "theme": the evaluation spectrum selector (id=spectrum-select, wrapped in a label reading "theme" from an earlier HTML insertion) and the real appearance theme selector (id=theme-select, label visually-hidden). Renamed spectrum label to "eval level" and appearance label to visible "appearance" (for=theme-select). Ids unchanged so JS/localStorage (foxdash-theme, foxdash-spectrum) untouched.

## Watch out
- Keep the two concepts' names distinct everywhere: spectrum/eval level (L0-L5, dataset.spectrumLevel) vs appearance theme (dark/light/white/oled, data-theme). Docs pane already uses "eval level" wording.
