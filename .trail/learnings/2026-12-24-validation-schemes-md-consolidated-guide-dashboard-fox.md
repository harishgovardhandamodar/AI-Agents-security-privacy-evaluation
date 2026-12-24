---
title: VALIDATION_SCHEMES.md consolidated guide + dashboard Documentation §4b + design doc 06
author: Fox
date: 2026-12-24
branch: feat/validation-schemes-docs
id: l-6fcc0656
scope: repo
status: active
src: agent
touches:
  - README.md
  - crates/dashboard/src/design_docs.rs
  - crates/dashboard/static/index.html
  - docs/ARCHITECTURE.md
---

## Decided
- New canonical docs/VALIDATION_SCHEMES.md: mental model (spectrum, execution modes, determinism, planes), 16-row scheme matrix, per-scheme sections (guardrail, cascade, swarm, four-way, taint, counterfactual, planner+temporal, DICQE lifecycle, alignment monitors, epistemic probing, fuzz/probes/imports/cassettes/collector/A2A, packs+matrix, reporting/ledger audit), which-scheme-for-which-question table, global honest limitations. Linked from docs/ARCHITECTURE.md index and README docs map.
- Dashboard Documentation tab: refreshed crates/core|sim|cli rows for new engines/commands, new section 4b table (planner/temporal/DICQE/alignment/epistemic/evidence schemes), CLI reference gains plan-eval/lifecycle/alignment/epistemic/pack-driven lines.
- Design & Architecture: new embedded doc 06-validation-schemes (mermaid scheme flowchart) registered in design_docs.rs (test count 5->6).

## Watch out
- Keep VALIDATION_SCHEMES.md, the Documentation tab section, and design doc 06 in sync when adding schemes (three surfaces, one canonical text).
