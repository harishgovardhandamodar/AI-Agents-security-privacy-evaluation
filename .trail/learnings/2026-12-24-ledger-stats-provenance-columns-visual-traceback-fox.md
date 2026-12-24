---
title: Ledger stats/provenance columns + visual traceback timeline (app.js renderTrace/loadLedger)
author: Fox
date: 2026-12-24
branch: feat/gui-ux-modes
id: l-1886ff93
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Ledger table redesigned: per-page stats strip (four-way counts), rich rows (four-way pill, spectrum/mode provenance line, leaked-channel pill with tooltip, utility %, parent arrow), whole-row click opens traceback, Clear filters button, debounced search input (350ms).
- Traceback redesigned: outcome tiles (verdict/score/loss/four-way/utility), vertical ancestry timeline with current-run highlight, extended provenance KV (spectrum/mode, four-way/utility, cassette, external source, benign control button, copyable spec/catalog/input/result hashes), privacy-channel pills with peak/occurrence tooltips, children as nodes with four-way pills, and a persistent replay-verification banner rendered into the trace view after replay (window._replayBanner keyed by run id).

## Watch out
- setUxMode must not re-showPane during init (refresh=false): its showPane call overwrote location.hash before the hash-restore read it, breaking #ledger deep links (fixed in this tranche).
- Dashboard app.js has no tile() helper (that's the sample extensions); dashboard tiles are consTile() inside .tk-tiles.
