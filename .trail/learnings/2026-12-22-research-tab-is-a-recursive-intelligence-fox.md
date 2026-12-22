---
title: "Research tab is a recursive intelligence loop, not a bibliography"
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-4979a1a7
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/research.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/tests/integration.rs
  - docs/DASHBOARD.md
  - docs/RESEARCH-EVALUATION.md
---

## Decided
- Research works carry coverage metadata (topics from RESEARCH_TOPICS, coverage_status implemented|partial|not-modeled, case_ids linking findings to A2A attack cases) with a CI test that every linked case id resolves. Suite coverage is computed weighted (implemented=1, partial=0.5) and exposed at GET /api/research/coverage with per-topic matrices, detector metrics, and cycle state.
- The radar (GET /api/research/radar) scans arXiv for multi-agent/LLM-agent security, safety, privacy, swarm and rogue-detection work, de-duplicates by version-stripped arXiv id against known_arxiv_ids() from work URLs, and degrades per-query. ARXIV_API_BASE overrides the endpoint (tests point it at a dead port).
- POST /api/research/plan deterministically synthesizes the Plan of Action from coverage gaps + evaluate_detectors() + ledger failure concentration + fresh radar papers + the deferred roadmap, records it as kind research_plan (full plan in outcome), and the next plan's cycle evidence counts experiments since it. Deterministic (no LLM) by design: auditable, testable offline.

## Watch out
- Coverage statuses are hand-assigned judgements in research.rs — when a case lands, update case_ids AND status together or the coverage matrix lies. The resolve test only checks ids exist, not placement.
- Plan generation fetches arXiv internally (720h window); offline it still produces a plan from ledger/coverage evidence — radar actions just vanish. UI shows the evidence summary so absence is visible.
