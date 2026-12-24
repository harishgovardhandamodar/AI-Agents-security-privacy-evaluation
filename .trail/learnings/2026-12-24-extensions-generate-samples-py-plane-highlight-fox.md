---
title: "extensions/generate_samples.py plane highlight toggle (cards, tests, topology nodes)"
author: Fox
date: 2026-12-24
branch: feat/testbench-extension
id: l-c1a3b67e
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
- Sample benches gained the private bench's Highlight-by-plane view: #plane-toggle checkbox + #plane-pills (Thinking/Control/Action/Observation with combined component+test counts). Pill click auto-checks the toggle and toggles PLANE_FILTER; unchecking clears the filter. applyPlaneHighlight() glows .plane-match and dims .dimmed across agent cards, arch rows and tc rows (data-plane from each component's primary plane / each TC's plane field), and topology diagram nodes via planeNode(data-id) mapping scoped to #topo-diagram.
- aeRenderDiagram re-applies the highlight after theme re-renders, so the view survives dark/light toggles.

## Watch out
- Primary-plane assignment is a modelling choice: hierarchical/coding leads count as Control (display string still says Thinking · Control), peer members and human-gated agents as Thinking, TC-03 as Action, TC-04/TC-05 as Observation. Pill counts can be 0 for Thinking in hierarchical/coding/sequential benches — correct per primary mapping, not a bug.
- Node mapping is ID-prefix based (W*/S*/TL action, C*/AG thinking, AU observation, else control; CTRL cluster excluded). Renaming diagram node IDs in diagram_mermaid() requires updating planeNode().
