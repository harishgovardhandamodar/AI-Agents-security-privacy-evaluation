---
title: "Swarm seeds must be hashed, never XORed"
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-c2fd504f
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
- `SeededRng::from_parts(&[u64])` (SplitMix-style mix per part) is the only way to combine seeds. Dashboard/CLI paths set exp.seed == input.seed, so the old `exp.seed ^ input.seed ^ const` cancelled to a constant and the user seed changed nothing. Swarm sim now uses four independent hashed streams (select/detect/spread/graph).
- Swarm is agent-level now: infections live on a topology adjacency graph, inherit archetype, stay infectious until detect+response quarantine lands, and spread along edges. Secondary infections are detectable agents, not a phantom counter (the old 15% cap made spread impossible for swarms < 7).

## Watch out
- Detector thresholds now carry a false-alarm price (expected_false_alarms, precision_estimate): lowering thresholds trades precision for recall in the same outcome. MTTD is reported with median/p95 and a censored fraction — never compare mean-MTTD-only configs.
