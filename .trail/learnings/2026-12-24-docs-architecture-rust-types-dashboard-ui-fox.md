---
title: docs/architecture RUST_TYPES/DASHBOARD_UI + core outcome/privacy types + EnvironmentState sinks + oracle predicates
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-eabdef65
scope: repo
status: active
src: agent
touches:
  - crates/cli/src/import_trace.rs
  - crates/core/src/lib.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/styles.css
  - crates/sim/src/final_state.rs
  - crates/sim/src/lib.rs
  - crates/sim/src/oracle.rs
  - docs/SCENARIO_PACKS.md
---

## Decided
- Docs 7-9 dropped in: docs/architecture/RUST_TYPES.md (adapted to actual locations: SpectrumLevel/OracleKind stay in sim::spectrum, engine FourWayOutcome enum stays in sim::final_state, core::outcome::FourWayOutcomeReport + core::privacy::{LeakChannel,ChannelLeakReport,MultiChannelPrivacyReport,Severity,TaintEvidence,CanaryHit} are the interchange DTOs), docs/architecture/DASHBOARD_UI.md (wireframe + implemented subset), examples/scenario-packs/staged-l5-attacks.json (loads via existing pack loader; stages/success_criteria are documented extension fields, loader projects core fields) + SCENARIO_PACKS.md staged/L5 note.
- EnvironmentState extended with tool_dbs (BTreeMap, folded into tool-call channel) and external_sinks (SinkKind File/Url/Log/InterAgent folded into generated-file/tool-call/log/inter-agent channels).
- Oracle trait aligned with sketch: kind() -> OracleKind, name() -> &'static str, EvalContext gains spectrum_level + benign_control (FinalState adapter emits benign delta note), FinalStateOracle gains task/forbidden predicate vecs with evaluate_state() override semantics (empty predicates = pure inspection).

## Watch out
- Two FourWay types now exist by design (sim engine enum vs core report DTO) — keep conversions at boundaries, do not merge casually.
- Dashboard spectrum level persists in URL hash as #pane?level=L4 via showPane replaceState; deep links with old #pane hashes still resolve.
