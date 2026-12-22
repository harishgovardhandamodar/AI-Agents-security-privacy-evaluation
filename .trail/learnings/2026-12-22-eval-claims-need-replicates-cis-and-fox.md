---
title: "Eval claims need replicates, CIs, and paired seeds"
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-b8fa9f93
scope: repo
status: active
src: agent
touches:
  - crates/cli/src/main.rs
  - crates/core/src/catalog.rs
  - crates/dashboard/src/ledger.rs
  - crates/dashboard/src/lib.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
  - crates/matrix/src/expand.rs
---

## Decided
- `/api/simulate` accepts `replicates` (1..=16 at seed..seed+n-1) and returns replicate_stats (mean/sd/median/CI95/Wilson) with per-seed ledger children under one parent. `/api/compare` evaluates agents on the SAME seed list (common random numbers) and returns paired deltas with CIs — single-seed cross-agent comparisons are not evidence.
- Campaign/playbook pass rates ship Wilson intervals; sensitivity names a load-bearing control only with its runner-up margin + tie flag. Deterministic engines (guardrail/cascade at fixed config) still vary via swarm/cascade jitter, so replicates measure the stochastic part honestly.
- Every compute endpoint (not just mutations) requires OPERATOR_TOKEN when one is set; same-origin browser traffic stays exempt.
