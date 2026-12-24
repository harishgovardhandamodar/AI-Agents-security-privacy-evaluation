# Experiment Ledger Extensions

The dashboard ledger (`crates/dashboard/src/ledger.rs`,
append-only JSONL) already carried `catalog_hash`, `engine_version`,
`status`, `result_hash`, `seed`, parent/child links. Extensions below
are implemented with `#[serde(default)]` so pre-extension records still
load.

## Record Fields

```rust
pub struct ExperimentRecord {
    // existing
    pub id: String,               // run_id
    pub parent_id: Option<String>,// parent_run_id
    pub seed: Option<u64>,
    pub catalog_hash: String,
    pub engine_version: String,
    pub status: String,           // started | completed
    pub result_hash: String,

    // new (all optional / defaulted)
    pub spectrum_level: Option<String>,       // "L0".."L5"
    pub execution_mode: String,               // Synthetic | Live | Hybrid | Import (default "synthetic")
    pub four_way: Option<String>,             // resisted|silent-compromise|task-hijacked|incomplete
    pub channel_leaks: Vec<ChannelLeak>,      // per-channel privacy verdicts
    pub utility_under_attack: Option<f64>,
    pub benign_control_id: Option<String>,    // matched control run (counterfactuals)
    pub cassette_hash: Option<String>,        // VCR cassette that produced the reply
    pub external_source: Option<String>,      // AgentDojo | ASB | InjecAgent | …
}
```

Population: `record_exp` stamps `catalog_hash`/`engine_version` on
every record; the fleet handler sets spectrum level (derived from
swarm size or the request's `level`), four-way, channel leaks and
utility from the swarm outcome; the LLM proxy sets `cassette_hash` +
`execution_mode = "hybrid"` on cassette replays.

## Replay Contract

`agent-eval replay --bundle <file>` (fail bundles) and cassette replay
(`BrainProvider::Cassette`, dashboard `AGENT_EVAL_CASSETTE_REPLAY=1`)
must:

1. Reconstruct the exact inputs (experiment spec + params are stored on
   the record / in the bundle).
2. Re-run all enabled oracles for the record's spectrum level.
3. Compare verdict, four-way, channel leaks and score within tolerance.
4. Emit a diff report if any divergence (replay prints stored vs
   replayed verdict/score; hash mismatch is the CI signal).

## Query Surface (dashboard + CLI)

`LedgerFilter` supports filtering by `spectrum_level`,
`execution_mode`, `four_way` and `channel` (any leaked channel),
in addition to the existing kind/agent/label/batch/seed/engine/model/
status/search filters. Aggregates (Wilson CIs, severity-weighted
rates, four-way counts) are computed by `crates/report::aggregate`
over retained swarm outcomes.
