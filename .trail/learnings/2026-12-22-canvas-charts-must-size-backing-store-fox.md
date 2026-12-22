---
title: Canvas charts must size backing store to display box x DPR
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-2a2b10ce
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/styles.css
---

## Decided
- `fitCanvas(cv, opts)` in `app.js` sizes every chart from its rendered box: CSS width 100%, backing store = CSS size x min(devicePixelRatio, 3), ctx transform preset so helpers draw in CSS pixels, and `aspect-ratio` locked from the canvas width/height attrs captured once in dataset (re-fits must not read back the resized backing dims or the aspect drifts). `opts.heightPx` exists for hbars, whose height is row-driven.
- Every chart helper registers a redraw closure in `chartRedraws` (keyed by canvas id); window resize, tab switches, and theme changes re-render visible charts. Charts drawn while their tab was hidden measure a 0-width box and fall back to attr size until the tab-switch redraw.

## Watch out
- Canvas ids must be unique across the whole page including form controls: the sim sparkline canvas was `id="sim-swarm"`, colliding with the swarm-size `<input>`, so `$("sim-swarm")` returned the input and `spark()` threw `cv.getContext is not a function` on every simulate (results still rendered, hence easy to miss). Renamed to `sim-spark`; check new canvas ids against existing form ids.
- Hardcoded hex in chart helpers (`#21262d`, `#e6edf3`, `#f85149`…) drifts from the fox-dash theme tokens; helpers now read `cssVar(--color-*)` so light/oled themes stay legible.
