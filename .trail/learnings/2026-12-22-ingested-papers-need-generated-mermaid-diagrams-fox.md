---
title: Ingested papers need generated Mermaid diagrams
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-3632fb29
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/research.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
---

## Decided
- Ingested radar papers now carry a generated Mermaid concept diagram in ingested_markdown (crates/dashboard/src/research.rs): paper -> linked evidence groups (patterns/scenarios/cascades/cases/detectors, only non-empty groups) -> intake verdict node with status + fact count. Because research_get renders ingested_markdown dynamically, already-persisted intake records gain the diagram without re-ingest.
- Radar cards get the same diagram client-side from ground_preview (radarGroundDiagram in app.js) inside a collapsed details element, activated via activateMermaid("#radar-list") and included in theme-change re-renders, because rendering 30 diagrams eagerly is wasteful but collapsed SVGs still swap in on expand.
- Library/list diagram counts for ingested works now count Mermaid blocks in the generated markdown instead of hard-coded 0.

## Watch out
- Diagram labels come from paper titles/ids (untrusted text): always quote-sanitize before embedding in Mermaid or one quote silently drops the whole diagram to source view.
- SVG counts in CDP are the reliable check (16/16 radar, 1/1 detail, 0 errors) — screenshot alone misses below-fold diagrams.
