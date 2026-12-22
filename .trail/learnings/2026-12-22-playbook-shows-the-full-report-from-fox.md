---
title: "Playbook shows the full report from the run, never a sample"
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-fc366162
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/tests/integration.rs
---

## Decided
- /api/playbook returns complete run aggregates (by_scenario/by_cascade/by_severity, full failed_cells list) plus a server-rendered report_md generated AFTER the ledger record so it carries the run id/seq + catalog hash. The UI renders that report verbatim (scrollable) with Download report.md; the worst-cells chart is explicitly labeled a top-10 slice of the failed list in the report.
- Planner phase runs also surface the full phase report_md in a details block instead of only a worst-3 sample.
- End-to-end tests must be catalog-mode independent: derive scenario ids from /api/dims (live records or synthetic- refs) instead of hardcoding live-catalog ids like fin-card-injection, which 400 in fallback mode. The playbook E2E test now also asserts report completeness and ledger replay hash equality.

## Watch out
- report_md contains the run id, so it differs per run by design; replay verification compares result_hash (outcome summary), not the report text.
- resolve_scenario already accepts synthetic-<domain>-<severity> ids in fallback mode — tests should use dims-derived ids so they pass live and air-gapped alike.
