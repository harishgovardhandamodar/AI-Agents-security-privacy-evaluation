---
title: "Documentation sub-tabs (10 grouped panels, hash-persisted) + illustrated VALIDATION_SCHEMES examples/diagrams"
author: Fox
date: 2026-12-24
branch: feat/docs-subtabs
id: l-cc9f892a
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/design/06-validation-schemes.md
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - docs/VALIDATION_SCHEMES.md
---

## Decided
- VALIDATION_SCHEMES.md expanded (~580 lines): pipeline flowchart, DICQE stateDiagram, alignment + epistemic flowcharts, worked examples from real runs (swarm smoke, plan-eval temporal violation tick 108, DICQE profile baselines table, sandbagging tick 0/49/50/149 table + alignment.json excerpt, epistemic category scores, sandbagging-coder JSON excerpt, mutate output, report epistemic excerpt), glossary, troubleshooting table.
- Dashboard Documentation tab split into 10 sub-tabs (Overview, Oracles & Privacy, Validation Schemes, Execution Modes, CLI Reference, Dashboard Guide, Python Collector, Packs & Adapters, Reporting & Ledger, Safety Caveat): panels regrouped from existing sections 1-12+4b/4c, bar persisted via localStorage + #docs?sub=<name> hash (showPane preserves it; initA11y hash parser now strips ?query so deep links incl ?level= restore correctly).
- Design doc 06 expanded with DICQE state diagram + baseline/worked tables; Documentation tab gained §4c worked-example details blocks.

## Watch out
- Restructuring index.html docs sections must be bounded to tab-docs (regex over whole file hits Architecture tab headings too).
- Duplicate CLI lines crept in during reapply — deduped; keep CLI reference single-sourced.
