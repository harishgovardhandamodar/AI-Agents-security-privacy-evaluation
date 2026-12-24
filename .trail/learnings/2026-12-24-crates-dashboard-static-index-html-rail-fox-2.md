---
title: "crates/dashboard/static/index.html rail icons as real spans (not ::after) + asset cache-bust v=3"
author: Fox
date: 2026-12-24
branch: feat/gui-ux-modes
id: l-5bfda12e
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Iconic rail mode now uses real <span class="rail-ico"> monograms inside each rail button (AG/SI/SW/TB/LE/RE/DA/DO) with the label in <span class="rail-txt"> hidden in iconic mode, replacing the font-size:0 + ::after attr(data-icon) technique that failed silently (stale CSS / malformed attributes from the original insertion left stray title fragments). Rail nav markup rebuilt cleanly; styles.css/app.js refs cache-busted with ?v=3.

## Watch out
- Iconic-mode techniques that hide text nodes (font-size:0 + pseudo-element content) are brittle across cached CSS — prefer real DOM spans for icon/labe
l swaps in this single-file static UI.
