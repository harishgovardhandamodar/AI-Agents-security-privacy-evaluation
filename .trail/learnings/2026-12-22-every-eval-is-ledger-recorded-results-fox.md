---
title: Every eval is ledger-recorded; results are never shown from cache
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-d09793fa
scope: repo
status: active
src: agent
touches:
  - ".env.example"
  - crates/dashboard/src/lib.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
  - docker-compose.yml
  - docs/DASHBOARD.md
---

## Decided
- Every eval execution (simulate, sensitivity, playbook, campaign, swarm, monitor start+completion, plan, adjudicate, llm_chat, a2a_run and each sweep arm under an a2a_sweep parent) appends an `ExperimentRecord` to the JSONL experiment ledger (`EXPERIMENT_LEDGER`, default `experiments.jsonl` next to the agent store) and stamps `experiment_run_id`/`ledger_seq`/`result_hash` onto its HTTP response. The UI shows an experiment chip with a traceback shortcut on every result surface.
- Records snapshot all trackable inputs: agent spec (+FNV spec hash), scenario id(s), seed, effective params, catalog live/fallback + counts, engine/backend/model, input/result content hashes (FNV-1a over canonical JSON), duration, and the original replayable request (secrets/prompts redacted for chat).
- Parent/child linkage: sensitivity parents to the last simulate, compare runs share a batch_id + per-agent label, planner phase runs parent to the plan, adjudication parents to the phase playbook, forced playbook re-runs to the previous playbook, sweep arms to the sweep, monitor_completed to monitor start. `GET /api/experiments/{run_id}` returns ancestors + children for traceback.
- Playbook "Show results" no longer renders a localStorage cache: it loads the newest playbook record from the ledger and re-executes its stored request as a child, then reports whether the result hash matches. Deterministic kinds (simulate/sensitivity/playbook/campaign/swarm) are replayable from the Ledger tab the same way; LLM/stream kinds are provenance-only.

## Watch out
- LLM chat ledger entries must never store prompt text — roles + char counts only (the ledger file lives on a shared volume).
- The deterministic engines make replay hash-verifiable only while catalog + code are unchanged; a hash mismatch on replay means inputs drifted, not that replay is broken.
- Monitor start records are written before streaming and completion records after the last tick; a client disconnect leaves a start entry with no completion child — that asymmetry is intentional and visible in the trace.
