---
title: Showcase reports cite live lab probes and ledger evidence
author: Fox
date: 2026-12-22
branch: feat/ui-ux-storytelling-assessment
id: l-d832f3eb
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/tests/integration.rs
  - docs/DASHBOARD.md
  - docs/RESEARCH-EVALUATION.md
  - examples/swarm-showcase/corporate-card.webm
  - examples/swarm-showcase/ecommerce-helpdesk.webm
  - examples/swarm-showcase/generate_artifacts.py
  - examples/swarm-showcase/medical-clinical.webm
  - examples/swarm-showcase/report.md
---

## Decided
- api_swarm_showcase probes the lab at generation time (DGX-01 dashboard/fox-services/llama-server/Ollama, GPU Node axiom /v1/models, DGX-00 Fox-Dash /api/data-sources) with 3s timeouts and measured latency; results land in response.lab.nodes, the report's Lab orchestration section (probe table + status-annotated Mermaid topology), and a ledger detection-evidence table (child run id/seq/hash per scenario).
- by_archetype now carries first_detect_tick (min across replicates) — the earliest-detection evidence per archetype.
- generate_artifacts.py appends to report.md behind a LAB-EVIDENCE-APPENDIX marker: content above the marker is preserved verbatim across regenerations; only the appendix segment is replaced. Never overwrite the committed report.

## Watch out
- Mermaid edge labels containing parentheses must be quoted (-->|"label (x)"|); unquoted parens silently drop the whole diagram to source view (caught by CDP console-warn capture, not by tests).
- Lab probe latencies are sub-ms on loopback and render as 0ms — measured, not fabricated; GPU Node over Tailscale shows real RTT.
