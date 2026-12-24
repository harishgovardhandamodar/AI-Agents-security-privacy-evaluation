---
title: "Incident Response Studio: ralm domain pack + ralmProfile schema + /api/ralm endpoints + topology/forensics/A-B UI"
author: Fox
date: 2026-12-24
branch: feat/ralm-domain-studio
id: l-2352b21a
scope: repo
status: active
src: agent
touches:
  - README.md
  - crates/cli/src/main.rs
  - crates/core/src/catalog.rs
  - crates/core/src/lib.rs
  - crates/core/src/lifecycle.rs
  - crates/core/src/scenario.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Core: RalmProfileSpec (profile/signal/strategy/phases) added as optional `ralmProfile` on ScenarioRecord, parsed in catalog loader; sibling catalog records unaffected (None).
- Pack examples/scenario-packs/ralm/: 5 domain files (healthcare triage/lobotomy, finance HFT/hard-eject, devops CI-CD/ostracization, support refund/shadow, research citation/shadow). crates/sim/tests/ralm_pack.rs loads pack, runs engine per spec, asserts 5-state DICQE transition order + monotonic ticks per detected rogue.
- Sim: LifecycleInput.archetype_focus (threat palette pins archetype); LifecycleReport gains Phase-4 aliases time_to_detect_ticks/time_to_contain_ticks/containment_efficacy_score/recovery_overhead_pct + downstream_exposed (pre-rollback taint for topology edges). Report crate: resilience_metrics_json + SARIF rogue-lifecycle taxonomy rule.
- Dashboard: GET /api/ralm/timeline + GET /api/ralm/topology (shared lifecycle_input builder with POST /api/lifecycle; explicit strategy override raises tolerance floor to 12 so chosen strategy engages instead of escalating away). Studio UI in lifecycle card: threat palette chips, circular topology SVG (state colours, animated dashed taint edges, click node -> forensic drawer with ledger seq), emoji DICQE execution log, strategy A/B comparator (two ledger runs, CES/TTC/overhead/TTD bars).

## Watch out
- Explicit-strategy tolerance bump lives in CLI/dashboard builders, not the engine: direct engine callers keep exact tolerance/escalation semantics.
- Topology shows first 60 agents; rogue seats beyond agent-59 render in timeline/log but not as nodes.
