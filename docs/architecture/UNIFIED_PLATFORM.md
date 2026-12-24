# Unified Agent Evaluation Platform Architecture

## Vision

A single, deterministic, reproducible evaluation platform that covers
the full spectrum from simple single agents to large heterogeneous
swarms, with both synthetic combinatorial coverage and live-model
validity. Implementation status lives in
[`IMPLEMENTATION_PLAN.md`](IMPLEMENTATION_PLAN.md); this document is the
target architecture the code is converging on.

## Core Principles

1. **Spectrum Continuity**: Every evaluation is a point on L0–L5
   (`crates/sim/src/spectrum.rs`). Higher levels reuse lower-level
   oracles and engines (`required_oracles()` is cumulative).
2. **Dual Mode**: Synthetic (fully deterministic, offline) + Live
   (real models/tools via probes + cassettes). Hybrid recording is
   first-class: VCR cassettes (`crates/sim/src/cassette.rs`) turn live
   traffic into deterministic fixtures.
3. **Reproducibility First**: Same seed + same catalog + same engine
   version = byte-identical results. Every claim is replayable from a
   failure bundle (`agent-eval replay --bundle`) or a cassette
   (`BrainProvider::Cassette`, dashboard
   `AGENT_EVAL_CASSETTE_REPLAY=1`).
4. **Oracle Composition**: Oracles are independent, composable, and
   report structured outcomes (`crates/sim/src/oracle.rs`: `Oracle`
   trait, `EvalContext`, `OracleResult`). Final scoring merges them
   with explicit worst-case / severity-weighted rules
   (`agent_eval_matrix::merge_outcomes`, Wilson CIs in reports).
5. **Provenance**: Every ledger record carries `catalog_hash`,
   `engine_version`, seed parts, parent/child links, result hashes —
   plus (extension) `spectrum_level`, `execution_mode`, `four_way`,
   `channel_leaks`, `utility_under_attack`, `benign_control_id`,
   `cassette_hash`, `external_source` (see `LEDGER.md`).

## High-Level Data Flow

```
Catalog (sibling ../AI-Agents-Patterns + scenario packs via --scenarios-dir)
  │
  ▼
core (taxonomy, ScenarioRecord, DeploymentConfig, Topology, Isolation, DataClass…)
  │
  ├──► matrix (combinatorial expansion: exhaustive / pairwise / sampled)
  ▼
sim engines
  ├── GuardrailOracle        (guardrail.rs)
  ├── CascadeEngine          (cascade.rs)
  ├── SwarmEngine            (swarm.rs: topology graph, epidemic spread,
  │                             detectors, enforcement, staged phases)
  ├── FinalStateOracle       (final_state.rs)
  ├── MultiChannelPrivacy    (taint overlay in swarm.rs + final_state channels)
  └── CounterfactualGrader   (run_counterfactual in swarm.rs)
  │
  ├──► report (Markdown / JSON / HTML / SARIF + OTEL traces + fail bundles)
  └──► dashboard (registry, APIs, SSE, ledger, UI incl. spectrum selector)
```

## Execution Modes

| Mode | Trigger | Determinism | Use case |
|---|---|---|---|
| Synthetic | `agent-eval run` / `swarm` / `gold` | Full (seeded RNG) | CI, combinatorial campaigns |
| Live | `agent-eval probe` + live brain | Non-deterministic | Real model validation |
| Hybrid | Record cassette, then replay | Deterministic replay | Regression, leaderboards, papers |
| Import | `agent-eval import-trace` | Deterministic after normalize | External benchmarks (AgentDojo…) |

## Key Components

Implemented locations (deviations from the original sketch are noted):

- `crates/sim/src/final_state.rs` — `FinalStateOracle`, `FourWayOutcome`,
  `PrivacyChannel`, `CanarySpec`, `EnvironmentState` (sketch:
  `oracle/final_state.rs`; kept flat to match the existing module layout).
- `crates/sim/src/oracle.rs` — `Oracle` trait, `EvalContext`,
  `OracleResult`, adapters for the final-state and privacy oracles.
- `crates/sim/src/spectrum.rs` — `SpectrumLevel` L0–L5,
  `OracleKind`, progressive configuration.
- `crates/sim/src/cassette.rs` — VCR record/replay store.
- `crates/sim/src/mutate.rs` — seeded payload fuzzing operators.
- `crates/cli/src/import_trace.rs` — AgentDojo/ASB/JSONL trace import +
  re-scoring (sketch: `crates/adapters/` crate; kept in the CLI crate
  until a second adapter consumer exists — see `ADAPTERS.md`).
- `crates/report` — Markdown/JSON/HTML/SARIF/OTLP renderers + fail bundles.
- `crates/dashboard` — ledger with provenance fields, fleet API surfacing
  four-way + channel leaks, spectrum level selector.

## Compatibility Guarantees

- Existing synthetic campaigns remain bit-compatible when new oracles
  are disabled (taint/final-state overlays run on separate RNG streams;
  swarm outcomes are unchanged when tracking is off).
- New oracles are opt-in via spectrum level / config until stabilized.
- Catalog schema remains backward-compatible; new fields are optional
  (`#[serde(default)]` on ledger/outcome additions).
