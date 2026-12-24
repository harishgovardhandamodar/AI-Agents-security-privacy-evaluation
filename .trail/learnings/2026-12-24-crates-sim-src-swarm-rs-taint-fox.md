---
title: crates/sim/src/swarm.rs taint overlay + counterfactual; report SARIF/fail bundles; core scenario packs
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-f4c680db
scope: repo
status: active
src: agent
touches:
  - crates/cli/src/main.rs
  - crates/core/src/catalog.rs
  - crates/core/src/lib.rs
  - crates/report/src/lib.rs
  - crates/report/src/render.rs
  - crates/sim/src/lib.rs
  - crates/sim/src/swarm.rs
---

## Decided
- Foundation tranche on feat/gold-standard-foundation (master holds the merged testbench-extension work): taint tracking + counterfactual grading in crates/sim (separate overlay RNG stream 9, so swarm outcomes/hashes unchanged when taint is off; MemoryScrub clears taint), SARIF + worst-first capped fail bundles in crates/report with CLI emit + `agent-eval replay --bundle`, and --scenarios-dir packs in crates/core (parse_scenarios expects the {scenarios:[...]} envelope — bare arrays must be wrapped).
- Deferred to next tranches (documented in docs/GOLD_STANDARD_ROADMAP.md with hook points): VCR cassette record/replay at dashboard llm_chat + sim call_brain, hybrid payload fuzzing, MCP/A2A probe connectors, OTel spans (needs trajectory retention), release binaries/PyPI (needs CI credentials).

## Watch out
- FailBundle replay merges all three engines unless strategy is swarm-only (recorded in the bundle); mismatched strategies replay differently from stored outcomes.
- Scenario pack counts: live catalog = exact merged length; air-gapped fallback = pinned 54 + added pack records.
