---
title: crates/dashboard/static/app.js syncs Fox-Dash palette into extension iframes (ae-theme)
author: Fox
date: 2026-12-24
branch: feat/testbench-extension
id: l-e70a6311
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
- Sample extension topology diagrams are Mermaid, not hand-drawn SVG, initialized with the same themeVariables recipe as Swarm Lab (mermaidOptions in crates/dashboard/static/app.js): elevated surface primary, strong border, accent lines, transparent background.
- CSS variables do not cross the iframe boundary, so the parent posts {type:"ae-theme", theme, vars} with its resolved --color-* values to the Test Bench frame on frame load (setExtensionFrame onload) and on every applyTheme. Samples (extensions/generate_samples.py JS) validate same-origin, apply vars to their own custom properties, and re-render via explicit mermaid.render() with unique ids + a busy/queue guard (run() proved fragile on toggles).

## Watch out
- Private sibling benches ignore ae-theme today; the postMessage is harmless to them. Only same-origin messages are accepted by the samples.
- Standalone sample CSS mirrors the four Fox-Dash themes (dark/light/white/oled) as [data-theme] blocks so direct file/server opens still theme correctly; when hosted, parent inline vars win.
