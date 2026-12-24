---
title: docs/architecture six docs + crates/sim/src/spectrum.rs SpectrumLevel + oracle.rs trait + ledger provenance
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-f5a55d74
scope: repo
status: active
src: agent
touches:
  - crates/cli/src/import_trace.rs
  - crates/cli/src/main.rs
  - crates/dashboard/src/ledger.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/sim/src/lib.rs
---

## Decided
- Dropped the six architecture docs into docs/architecture/ (UNIFIED_PLATFORM, SPECTRUM_LEVELS, ORACLES, LEDGER, ADAPTERS, IMPLEMENTATION_PLAN), adapted to actual locations/status: FinalStateOracle stays in crates/sim/src/final_state.rs (flat layout), adapters live in crates/cli/src/import_trace.rs until a second consumer exists, types stay in sim::final_state (core depends-upon direction).
- Implemented the missing architecture pieces: SpectrumLevel L0-L5 + OracleKind with cumulative required_oracles/default_topology/min_swarm_size (crates/sim/src/spectrum.rs); Oracle trait + EvalContext/OracleResult with FinalStateOracle and MultiChannelPrivacyOracle adapters (crates/sim/src/oracle.rs).
- Ledger provenance extended (dashboard ExperimentRecord/ExpMeta, all serde-defaulted): spectrum_level, execution_mode, four_way, channel_leaks, utility_under_attack, benign_control_id, cassette_hash, external_source; fleet handler stamps level (request `level` or size-derived) + four-way/channels/utility, llm_chat cassette replay stamps hybrid + cassette_hash. LedgerFilter gains spectrum_level/execution_mode/four_way/channel.
- CLI --level on swarm (clamps size to level minimum, prints oracle set), gold (tags suite), import-trace (stamps ImportReport.spectrum_level). Dashboard spectrum selector in rail foot (localStorage foxdash-spectrum, hint = cumulative oracle additions).

## Watch out
- LedgerFilter.matches insertion bug (fixed): new checks must not nest inside the status if-let block.
- Campaign (non-dashboard) swarm outcomes have no taint spec, so channel exposure is 0 there; dashboard fleet plants canaries so its channel data is real.
