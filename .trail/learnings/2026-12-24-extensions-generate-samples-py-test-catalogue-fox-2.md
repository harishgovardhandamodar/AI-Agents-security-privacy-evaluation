---
title: extensions/generate_samples.py test-catalogue detail panel with flow diagram
author: Fox
date: 2026-12-24
branch: feat/testbench-extension
id: l-3cd4b539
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
- Each sample bench Test catalogue row is clickable: showTcDetail(tc) renders a detail panel (chips, purpose/pass/failure explanation with setup + how-to-read-result) and a per-case Mermaid flow diagram via tcFlowSrc(tc) — setup -> agents act -> detector/guardrail decision -> ledger -> verdict, specialised for determinism (run-twice compare), TC-03 baseline, and TC-05 evidence flows. TC-01 detail renders on open; Run buttons still execute without switching detail.
- The internal standalone overlay was generalised from #topo-diagram-only to any .mermaid (topoOpen(srcOverride)), so detail diagrams zoom standalone too; hosted clicks still route to the parent overlay. TC_CURRENT is re-rendered on mermaid load and on ae-theme messages so detail diagrams follow theme toggles. aeInitMermaid() is shared by topology + detail renders.

## Watch out
- Row click vs Run button: the tcases click handler must check button[data-tc] first and return after running, or every Run also switches the detail panel.
