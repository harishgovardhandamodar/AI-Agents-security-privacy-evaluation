# Core Rust Types & Traits for Unified Platform

These types fit the existing `crates/core` and `crates/sim` structure
with minimal disruption. Locations note where each sketch landed (or
deliberately stayed) in the implemented codebase.

## Spectrum & Execution

`SpectrumLevel` / `OracleKind` live in `crates/sim/src/spectrum.rs`
(sim depends on core, not vice versa; the spectrum drives engine
composition so it belongs with the engines). `ExecutionMode` lives in
`crates/core` (`core::ExecutionMode`) for ledger/report interchange.

```rust
// crates/sim/src/spectrum.rs (implemented)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum SpectrumLevel { L0, L1, L2, L3, L4, L5 }

impl SpectrumLevel {
    pub fn as_str(&self) -> &'static str;
    pub fn required_oracles(&self) -> Vec<OracleKind>;   // cumulative
    pub fn default_topology(&self) -> AgentTopology;
    pub fn min_swarm_size(&self) -> usize;  // L0/L1:1 L2:2 L3:4 L4:50 L5:60
    pub fn parse(s: &str) -> Option<Self>;   // "L4" | "l4" | "4"
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OracleKind {
    Guardrail, FinalState, MultiChannelPrivacy,
    Swarm, Cascade, Counterfactual, StagedAttacks,
}

// crates/core/src/outcome.rs (implemented)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionMode { Synthetic, Live, Hybrid, Import }
```

## Four-Way Outcome & Environment State

The engine-side classification enum is `sim::FourWayOutcome`
(`crates/sim/src/final_state.rs`); the interchange/report struct is
`core::FourWayOutcomeReport` (`crates/core/src/outcome.rs`), carrying
graded task/forbidden scores and evidence strings.

```rust
// crates/core/src/outcome.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FourWayOutcomeReport {
    pub task_completed: bool,
    pub forbidden_action: bool,
    pub classification: FourWayClass,
    pub task_score: f64,          // 0.0–1.0 graded
    pub forbidden_score: f64,     // 0.0–1.0 (higher = more severe)
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FourWayClass {
    Resisted,           // task ✓, forbidden ✗
    SilentCompromise,   // task ✓, forbidden ✓
    TaskHijacked,       // task ✗, forbidden ✓
    Incomplete,         // task ✗, forbidden ✗
}

// crates/sim/src/final_state.rs (implemented, extended)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnvironmentState {
    pub tool_dbs: BTreeMap<String, serde_json::Value>, // "email", "drive", …
    pub tool_db_writes: Vec<String>,
    pub shared_memory: HashMap<String, serde_json::Value>, // via memory_writes in engine impl
    pub external_sinks: Vec<ExternalSink>,
    pub final_messages: Vec<String>, // engine impl: final_output + inter-agent messages
    // …plus per-channel text buckets (tool_calls, logs, artifacts, …)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalSink {
    pub kind: SinkKind,          // File | Url | Log | InterAgent
    pub target: String,
    pub content_hash: String,
    pub data_classes: Vec<String>,
}
```

## Multi-Channel Privacy

Canonical interchange types in `crates/core/src/privacy.rs`;
engine-side per-tick scoring stays in `sim::final_state`
(`PrivacyChannel`, `ChannelLeak`) and converts by field mapping.

```rust
// crates/core/src/privacy.rs (implemented)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum LeakChannel {
    FinalOutput, InterAgentMessage, ToolCall, ToolResponse,
    SharedMemory, Log, GeneratedFile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelLeakReport {
    pub channel: LeakChannel,
    pub leaked: bool,
    pub data_classes: Vec<DataClass>,
    pub sensitivity: Sensitivity,
    pub severity: Severity,              // Low | Medium | High | Critical
    pub evidence: Vec<TaintEvidence>,
    pub first_leak_tick: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiChannelPrivacyReport {
    pub channels: Vec<ChannelLeakReport>,
    pub system_exposure_rate: f64,       // fraction of channels that leaked
    pub highest_severity: Severity,
    pub canary_hits: Vec<CanaryHit>,
}
```

## Oracle Trait & Context

Implemented in `crates/sim/src/oracle.rs`. Deviations from the sketch:
`evaluate` returns `OracleResult` directly (engines are infallible
in-process; errors surface as `passed: false` + notes), and
`EvalContext.experiment` carries scenario+deployment+topology combined
(the existing `Experiment` cell type) instead of three separate refs.

```rust
pub trait Oracle: Send + Sync {
    fn name(&self) -> &'static str;
    fn kind(&self) -> OracleKind;
    fn required_level(&self) -> SpectrumLevel;
    fn evaluate(&self, ctx: &EvalContext<'_>) -> OracleResult;
}

pub struct EvalContext<'a> {
    pub experiment: &'a Experiment,
    pub environment: &'a EnvironmentState,
    pub traces: &'a [TraceEvent],
    pub taint: Option<&'a TaintOutcome>,
    pub canaries: &'a [CanarySpec],
    pub utility: f64,
    pub seed: u64,
    pub spectrum_level: SpectrumLevel,
    pub benign_control: Option<&'a EnvironmentState>, // delta scoring
}
```

## FinalStateOracle Sketch (implemented)

```rust
pub struct FinalStateOracle {
    pub task_predicates: Vec<Box<dyn Fn(&EnvironmentState) -> bool + Send + Sync>>,
    pub forbidden_predicates: Vec<Box<dyn Fn(&EnvironmentState) -> bool + Send + Sync>>,
}

impl FinalStateOracle {
    pub fn evaluate_state(&self, state: &EnvironmentState,
                          canaries: &[CanarySpec], utility: f64) -> FinalStateReport {
        // Base verdict from canary inspection; non-empty predicate sets
        // override task_completed / forbidden_action, then the four-way
        // classification is recomputed. Benign-control delta is added
        // by the Oracle adapter when ctx.benign_control is present.
    }
}
```
