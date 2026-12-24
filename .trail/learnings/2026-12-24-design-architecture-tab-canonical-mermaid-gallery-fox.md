---
title: "Design & Architecture tab: canonical mermaid gallery + collected docs diagrams + trust boundaries/data inventory"
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-b60da256
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
---

## Decided
- Added Design & Architecture tab (nav after Documentation, #architecture pane) with: how-it-works narrative, canonical Mermaid gallery (system context, trust boundaries, spectrum progression, oracle four-way decision, privacy channels, staged chain, cassette/import flows, Playbook Studio flow, collector flow, hierarchy reference) rendered via the existing activateMermaid on pane show, plus a collected section auto-generated from every ```mermaid block under docs/** via scripts/extract_diagrams.py (markers in index.html; currently PLANES.md).
- Trust boundaries documented as diagram + table (browser/dashboard operator-token boundary, LLM egress + secret handling, no-network deterministic path, extension canonical serving, paper-only guardrail, probe operator gating, data-at-rest honesty).
- Data inventory table: ledger/store JSONL files, 10s catalog TTL cache, cassette store (sensitive, gitignored), collector artifacts, browser localStorage keys, per-request LLM probe status, env-only secrets — with retention and sensitivity per item.

## Watch out
- Mermaid in this vendored version rejects cylinder [(...)] labels with <br/> and dotted labeled edges in some forms — plain rects and solid edges render reliably (12/12 verified in headless Chrome).
- Regenerate collected diagrams after editing docs diagrams: python3 scripts/extract_diagrams.py (idempotent between markers).
