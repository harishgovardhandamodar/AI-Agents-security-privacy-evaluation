---
title: crates/dashboard/static/app.js routes extension-frame diagram clicks to parent overlay
author: Fox
date: 2026-12-24
branch: feat/testbench-extension
id: l-89139f87
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - docs/DASHBOARD.md
  - extensions/README.md
  - extensions/coding-supervisor/index.html
  - extensions/crypto-council/index.html
  - extensions/crypto-hierarchical/index.html
  - extensions/drugdiscovery-hierarchical/index.html
  - extensions/drugdiscovery-human-gated/index.html
  - extensions/ecommerce-sequential/index.html
  - extensions/finance-council/index.html
---

## Decided
- Clicks inside the Test Bench extension iframe do not bubble to the parent, so attachExtensionDiagramOverlay() (called from setExtensionFrame onload) installs a guarded-once click listener on the same-origin frame document and routes .mermaid clicks into the dashboard's existing openDiagramOverlay — full-window, zoom/pan/Fit/Esc, same controls as Swarm Lab diagrams.
- The ae-theme payload now carries diagramOverlay:true; sample benches (extensions/generate_samples.py) set AE_PARENT_OVERLAY from it and suppress their own internal topo overlay when hosted, so exactly one overlay opens. Standalone bench opens (no parent sync) use the internal overlay with identical controls.

## Watch out
- Cross-origin extensions cannot be hooked this way; sample internal overlay is suppressed only after a same-origin parent sync sets the flag, so a non-hooking host still gets the internal overlay as fallback.
- The parent overlay clones the SVG cross-document (same-origin adoption); verified working in headless Chrome for hierarchical + council benches.
