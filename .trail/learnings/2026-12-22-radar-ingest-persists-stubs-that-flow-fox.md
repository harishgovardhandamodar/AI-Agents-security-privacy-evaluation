---
title: Radar ingest persists stubs that flow into coverage and plans
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-948c057b
scope: repo
status: active
src: agent
touches:
  - ".env.example"
  - crates/dashboard/src/lib.rs
  - crates/dashboard/src/research.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/tests/integration.rs
  - docs/DASHBOARD.md
  - docs/RESEARCH-EVALUATION.md
---

## Decided
- Bulk ingest (POST /api/research/ingest) fetches selected arXiv ids server-side via id_list, de-duplicates against embedded + ingested arXiv ids (version-stripped), and persists IngestedWork stubs to research-ingested.jsonl (RESEARCH_STORE, default next to the agent store), loaded at startup into AppState.ingested.
- Ingested works merge into every surface through all_work_lites(): library list/detail (abstract-derived ground fact, labeled intake), coverage matrix (not-modeled gaps), known-set radar dedupe, and Plan of Action gap actions — so selecting papers in Radar visibly changes coverage % and the next plan.
- Stubs are honest: coverage_status starts not-modeled and markdown says grounding is pending; ingest never fabricates section-level facts. The arXiv base URL lives on AppState (ARXIV_API_BASE at startup) so tests stub it per-server instead of racing env vars.

## Watch out
- Ingested records live in the /data volume, not git: a fresh checkout starts at the 13 embedded works. QA ingested 17 real papers into the live volume — treat data/research-ingested.jsonl as runtime state, never commit it.
