---
title: "RALM D.I.C.Q.E.: core lifecycle state machine + RogueResponseEngine + honeypot mock + lifecycle CLI/dashboard"
author: Fox
date: 2026-12-24
branch: feat/rogue-lifecycle-dicqe
id: l-61bf03b1
scope: repo
status: active
src: agent
touches:
  - README.md
  - crates/cli/src/main.rs
  - crates/core/src/lib.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/sim/src/lib.rs
---

## Decided
- Core (crates/core/src/lifecycle.rs): RogueLifecycleState (Normal/Suspect(u8)/Isolated/Contained/Quarantined/Extracted/Terminated) with can_transition_to guard, PullOutStrategy (5), DetectSignal (4), ResponseProfile (trading/healthcare/devops/research) with default ContainmentPolicy per profile, LifecycleTransition.
- Sim (crates/sim/src/lifecycle.rs): run_lifecycle drives rogues Detect->Isolate->Contain->Quarantine->Extract; per-archetype detection delays (guarded x0.6), signal by archetype, tolerance breach escalates to HardEject, rollback cuts tainted downstream ~4x improving CES, HoneypotToolServer mock (always synthetic HONEYPOT-SYNTHETIC responses, records captures) used under HoneypotRedirect. Metrics TTD/TTC/CES/recovery-overhead + per-rogue utility-after bands per strategy.
- CLI `agent-eval lifecycle --profile ... [--strategy ...]` writes lifecycle.{json,md}; `swarm --lifecycle` adds same files to campaign out. Dashboard POST /api/lifecycle (ledger-recorded) + Threat Response Timeline card in Swarms tab (state chips with ticks, before/after utility bars).
- Scenario pack examples/scenario-packs/rogue-lifecycle/ (4 thematic), baseline artifacts examples/rogue-lifecycle-baseline/{trading,healthcare,devops,research}/, docs/ROGUE_LIFECYCLE.md.

## Watch out
- Profile tolerances must exceed typical detection+isolation sums or every rogue escalates to HardEject and profile strategies never engage (healthcare tolerance 4, devops 6, research 12; trading 1 forces immediate eject by design).
- Detection delays/utilities are seeded model constants — comparisons are within-model; docs state this honestly.
