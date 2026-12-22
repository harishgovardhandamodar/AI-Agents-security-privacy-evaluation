---
title: Radar intake papers are auto-grounded at ingest
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-6caa0c4a
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/research.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - docs/DASHBOARD.md
  - docs/RESEARCH-EVALUATION.md
---

## Decided
- ground_paper() in crates/dashboard/src/routes.rs scores title+abstract against live catalog patterns/scenarios/cascades (>=3 distinctive tokens), A2A attack cases (>=2), and detector keywords; results persist on IngestedWork (ground facts with sources, pattern/scenario/cascade/case ids, detectors) in crates/dashboard/src/research.rs with serde defaults so legacy JSONL records still load.
- Coverage status upgrades to partial on strong grounding (cases+(patterns|scenarios), or >=2 patterns+scenario, or >=2 cases), because a patterns+scenarios-only paper like GHOST (arXiv:2612.20060) is genuinely mapped even without an A2A case hit.
- Radar fetch annotates each paper with ground_preview so grounding is visible before intake; thresholds were tightened from >=2 to >=3 catalog tokens after live radar showed spurious links on off-topic papers.

## Watch out
- Keyword grounding claims topical linkage only — every fact source says so implicitly via catalog/test taxonomy citation; full-text verification is still the documented next step in ingested_markdown.
- Existing persisted ingested records keep their at-ingest status/facts (snapshot semantics); re-ingest is blocked by de-dup, so old stubs stay stubs until manually re-grounded.
