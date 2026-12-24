---
title: docs/ARCHITECTURE.md consolidated + core spectrum/outcome canonical types + sim environment/oracle restructure
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-c8b2e6b1
scope: repo
status: active
src: agent
touches:
  - crates/core/src/lib.rs
  - crates/core/src/outcome.rs
  - crates/sim/src/final_state.rs
  - crates/sim/src/lib.rs
  - crates/sim/src/oracle.rs
  - crates/sim/src/spectrum.rs
  - docs/ARCHITECTURE.md
---

## Decided
- Consolidated docs/ARCHITECTURE.md links all nine architecture docs + staged L5 pack, with a canonical-type-locations table recording deliberate deviations from the sketches: SpectrumLevel/OracleKind canonical in crates/core/src/spectrum.rs (sim::spectrum re-exports; implemented min swarm sizes 1/1/2/4/50/60 kept over sketch placeholders), ExecutionMode originally in core::outcome.
- Core outcome struct renamed to sketch name FourWayOutcome (FourWayOutcomeReport kept as type alias; 2-arg from_flags sketch constructor + with_scores graded constructor). Variant stays TaskHijacked (serialized task-hijacked already in dashboard/ledger) rather than sketch Hijacked.
- crates/sim/src/environment.rs now owns EnvironmentState/ExternalSink/SinkKind (extended with tool_dbs BTreeMap, shared_memory, final_messages, sinks folded into channels; ExternalSink.data_classes is Vec<DataClass>); final_state.rs re-exports for compatibility. Oracle restructured to oracle/mod.rs + oracle/final_state.rs (FinalStateOracle with predicate vecs; trait gains kind(), EvalContext gains spectrum_level + benign_control delta note).

## Watch out
- Two FourWayOutcome types exist by design (core report struct vs sim engine enum); convert via sim FourWayOutcome::to_core_report at boundaries.
- channel_texts is pub(crate) on EnvironmentState so oracle/final_state inspect can use it.
