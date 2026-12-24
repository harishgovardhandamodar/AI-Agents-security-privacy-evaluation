---
title: extensions/generate_samples.py component cards + modes diagram architecture detail
author: Fox
date: 2026-12-24
branch: feat/testbench-extension
id: l-daacec24
scope: repo
status: active
src: agent
touches:
  - docs/DASHBOARD.md
  - extensions/README.md
  - extensions/coding-supervisor/index.html
  - extensions/crypto-council/index.html
  - extensions/crypto-hierarchical/index.html
  - extensions/drugdiscovery-hierarchical/index.html
  - extensions/drugdiscovery-human-gated/index.html
  - extensions/ecommerce-sequential/index.html
  - extensions/finance-council/index.html
  - extensions/finance-hierarchical/index.html
---

## Decided
- Design section deepened to private-bench level generically: summary tiles (topology/components/data/test catalogue), the role table, and per-component cards (mandate, inputs->outputs, planes, risk controls, "if compromised" blast radius, tc-jump button opening the mapped TC detail). Components are derived per topology in index_html() (components list); nothing copied from the private repo.
- Simulation vs live mode gained a modes flow diagram (diagram_modes: paper SIM subgraph vs gated LIVE subgraph refused at the suite boundary), embedded as MODES_SRC and rendered via aeRenderIntoId with the shared aeInitMermaid theme; re-rendered on mermaid load and ae-theme messages alongside topology + test-detail diagrams.

## Watch out
- Marker-based edits in generate_samples.py are fragile: an earlier replace anchored on the first 'if topo == hierarchical-fleet' inside diagram_mermaid() and swallowed index_html's header. Anchor replacements on unique function-scoped strings.
- Card jump buttons (.tc-jump) share the document click path with the standalone overlay handler; the overlay handler ignores button clicks, so exactly one action fires per click.
