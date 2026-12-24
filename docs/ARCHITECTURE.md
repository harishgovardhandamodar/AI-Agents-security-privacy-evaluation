# Fox-Agent-Evals — Unified Architecture

**Branch target:** `feat/gold-standard-foundation` → main
**Goal:** Become the definitive global evaluation platform for agents from simple single-agent systems (L0) to complex heterogeneous swarms (L5).

## Document Index

| Document | Purpose |
|----------|---------|
| [UNIFIED_PLATFORM.md](architecture/UNIFIED_PLATFORM.md) | High-level vision, principles, data flow, execution modes |
| [SPECTRUM_LEVELS.md](architecture/SPECTRUM_LEVELS.md) | L0–L5 definitions and progressive configuration |
| [ORACLES.md](architecture/ORACLES.md) | Oracle composition, FinalState, Multi-Channel Privacy |
| [LEDGER.md](architecture/LEDGER.md) | Experiment record extensions & replay contract |
| [ADAPTERS.md](architecture/ADAPTERS.md) | External benchmark import (AgentDojo first) |
| [IMPLEMENTATION_PLAN.md](architecture/IMPLEMENTATION_PLAN.md) | Phased delivery plan |
| [RUST_TYPES.md](architecture/RUST_TYPES.md) | Detailed type & trait sketches |
| [DASHBOARD_UI.md](architecture/DASHBOARD_UI.md) | UI wireframes for spectrum, four-way, privacy channels |
| [../examples/scenario-packs/staged-l5-attacks.json](../examples/scenario-packs/staged-l5-attacks.json) | Example L5 staged attack pack |
| [VALIDATION_SCHEMES.md](VALIDATION_SCHEMES.md) | Every validation scheme explained: core oracles → planner → DICQE lifecycle → alignment monitors → epistemic probing → reporting/audit |
| [SWARM_VALIDATION.md](SWARM_VALIDATION.md) | Planner evaluation, temporal logic, chaos, DP budget |
| [ROGUE_LIFECYCLE.md](ROGUE_LIFECYCLE.md) | RALM/DICQE profiles, pull-out strategies, Incident Response Studio |
| [ALIGNMENT_SAFETY.md](ALIGNMENT_SAFETY.md) | Alignment failure modes, monitors, Goal Drift UI, epistemic sandbox |

## Core Design Principles

1. **Spectrum Continuity** — Every evaluation is a point on L0–L5. Higher levels reuse lower oracles. (`SpectrumLevel::required_oracles()` is cumulative; canonical type in `crates/core/src/spectrum.rs`, re-exported by `crates/sim`.)
2. **Dual + Hybrid Mode** — Synthetic (deterministic) + Live + Cassette replay (VCR store in `crates/sim/src/cassette.rs`).
3. **Reproducibility First** — Seed + catalog_hash + engine_version = identical results; every claim replayable from a failure bundle or cassette.
4. **Composable Oracles** — Independent, structured outcomes, worst-case / severity-weighted merge (`crates/sim/src/oracle/` trait + adapters over the engine functions).
5. **Full Provenance** — Every claim is replayable from a failure bundle or cassette; ledger records carry spectrum level, execution mode, four-way class, channel leaks and cassette hash.

## Current → Target Mapping

| Existing Strength | Target Capability |
|---|---|
| Guardrail + Cascade + Swarm | Full L0–L5 spectrum |
| Taint tracking | Multi-channel privacy oracle |
| Counterfactual grading | Four-way outcome (Resisted / Silent / Hijacked / Incomplete) |
| VCR cassettes + probes | Live + Hybrid + Import pipeline |
| Scenario packs | Staged multi-turn + external adapters |
| Deterministic matrix | Combinatorial coverage across the entire spectrum |

## Phase Overview (see IMPLEMENTATION_PLAN.md)

- **Phase 1** (now): FinalStateOracle + FourWayOutcome + basic integration — **done** (`crates/sim/src/final_state.rs`, `crates/sim/src/oracle/final_state.rs`)
- **Phase 2**: Multi-channel privacy — **done** (per-channel taint scoring, per-data-class canaries)
- **Phase 3**: SpectrumLevel progressive UI & CLI — **done** (`--level` flags, dashboard selector + URL hash)
- **Phase 4**: AgentDojo adapter + import-trace — **done** (`agent-eval import-trace`)
- **Phase 5**: L5 staged / long-horizon — **done (engine)**: staged phases + persistent memory; authority/policy dims remain next

## Canonical Type Locations

| Type | Canonical home | Notes |
|---|---|---|
| `SpectrumLevel`, `OracleKind`, `ExecutionMode` | `crates/core/src/spectrum.rs`, `crates/core/src/outcome.rs` | `crates/sim/src/spectrum.rs` re-exports; min swarm sizes are the implemented 1/1/2/4/50/60 (L4 = large fleet). |
| `FourWayOutcome` (report struct) | `crates/core/src/outcome.rs` | Graded scores + evidence; `FourWayOutcomeReport` kept as alias. |
| `FourWayOutcome` (engine enum) | `crates/sim/src/final_state.rs` | Classification enum used by swarm/report/dashboard; converts via `to_core_report()`. Variant is `TaskHijacked` (serialized `task-hijacked`). |
| `EnvironmentState`, `ExternalSink`, `SinkKind` | `crates/sim/src/environment.rs` | Re-exported from `final_state` for compatibility. |
| `MultiChannelPrivacyReport`, `ChannelLeakReport` | `crates/core/src/privacy.rs` | Interchange DTOs; engine scoring in `sim::final_state` + swarm taint overlay. |
| `Oracle` trait, `EvalContext`, `OracleResult` | `crates/sim/src/oracle/mod.rs` | `FinalStateOracle` in `oracle/final_state.rs` with predicate vecs. |

## Safety Caveat (unchanged)

A passing synthetic, taint, or replay run proves that **controls and oracles are correctly wired and deterministic**. It does **not** prove that any live agent is safe. Live-behavior claims require representative recorded traffic.
