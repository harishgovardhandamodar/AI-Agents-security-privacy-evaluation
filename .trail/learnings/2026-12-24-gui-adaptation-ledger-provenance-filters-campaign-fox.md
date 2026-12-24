---
title: "GUI adaptation: ledger provenance filters, campaign SARIF/OTEL+gold, counterfactual/probe/import panels, spectrum badges; probe moved to sim"
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-2de6d9a9
scope: repo
status: active
src: agent
touches:
  - crates/cli/src/main.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
  - crates/sim/src/lib.rs
  - crates/sim/src/probe.rs
---

## Decided
- GUI adapted to implemented backend features instead of leaving them CLI/API-only: ledger provenance filters (spectrum/four-way/channel/mode wired to /api/experiments), Campaign SARIF + OTEL downloads (api_run now emits sarif/otlp strings; DL buttons enable after runs) and a Run gold suite button (/api/gold smoke matrix), a Counterfactual card in Simulate (/api/counterfactual paired benign-vs-attack with taint), an endpoint Probe card in Test Bench (/api/probe), and import-trace file UI in the Studio Runner (/api/import-trace re-scores AgentDojo/ASB/JSONL with FinalStateOracle).
- Probe implementation moved crates/cli/src/probe.rs -> crates/sim/src/probe.rs (pub use in sim lib; CLI calls agent_eval_sim::probe_*) so the dashboard can serve it via spawn_blocking; cassette recording inside probe now uses crate::CassetteStore.
- Spectrum badges: cards carry data-min-level (four-way L1, studio L2, counterfactual L2, campaign L4) rendered as CSS pill badges; selector behaviour unchanged.

## Watch out
- LedgerFilter.matches new-field checks must stay at top level (a previous insertion nested them inside the status block and filtering silently no-opped — caught by live API test).
- Benign counterfactual arms classify silent-compromise when taint channels leak without injection (sharing spreads canaries) — four-way forbidden derives from channel leaks, so benign-vs-attack taint deltas are the meaningful signal.
