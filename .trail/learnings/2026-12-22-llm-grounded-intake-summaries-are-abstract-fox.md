---
title: LLM-grounded intake summaries are abstract-only and validated
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-ba5c4f53
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/lib.rs
  - crates/dashboard/src/research.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - docs/DASHBOARD.md
  - docs/RESEARCH-EVALUATION.md
---

## Decided
- Radar-intake LLM pipeline: POST /api/research/{id}/summarize calls the local Qwen4-35B brain (brain_from_env, thinking=false) with the abstract only and keyword-grounding hints marked verify-don't-force; strict JSON summary (problem/method/findings/relevance/limitations, unknowns must be marked not-stated) plus paper-specific Mermaid. Mermaid is validated server-side (flowchart only, bounded, balanced quotes, no subgraph/classDef/click, node counting by occurrences not lines) with fallback to the deterministic keyword diagram; summary kept either way.
- Persistence is append-only with last-by-id dedup on load (load_ingested) and update_ingested_work replace-in-memory, because the JSONL store appends whole records.
- Everything is labelled abstract-based in markdown/UI/response (source="abstract"); embedded human-grounded works are rejected by the endpoint.

## Watch out
- LLM diagram labels are untrusted text rendered as SVG innerHTML by the dashboard Mermaid pipeline — validation (no click/classDef/subgraph, balanced quotes, size caps) is the security boundary, not the prompt.
- A summarize call takes ~30s on the local 35B; batch-ingest stays deterministic/fast and LLM grounding is an explicit per-paper action (UI button), never inline in bulk ingest.
