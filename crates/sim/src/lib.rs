//! Deterministic simulation engines: seeded RNG, guardrail oracle,
//! swarm/rogue simulation, cascade spread.
//!
//! Mirrors sibling logic: `js/bench.js` (oracle + `btEffectiveControls`),
//! `js/rogue.js` (swarm ticks, detectors, `RG_SPREAD_P`, SLA), and
//! `data/cascades.json` propagation classes.

mod cascade;
mod cassette;
mod experiment;
pub mod final_state;
mod environment;
mod guardrail;
pub mod alignment;
pub mod lifecycle;
pub mod monitors;
pub mod quarantine;
mod oracle;
mod spectrum;
mod mutate;
pub mod planner_eval;
pub mod probe;
mod rng;
mod stats;
mod swarm;
mod a2a_trading;

pub use cascade::{run_cascade, CascadeInput, CascadeOutcome};
pub use cassette::{canonical_json, cassette_hash, CassetteEntry, CassetteStore};
pub use experiment::{Experiment, SimOutcome, Verdict};
pub use final_state::{
    CanarySpec, ChannelLeak, EnvironmentState, ExternalSink, FinalStateOracle, FinalStateReport,
    FourWayOutcome, PrivacyChannel, SinkKind,
};
pub use alignment::{
    evaluate_alignment, render_alignment_markdown, AlignmentInput, AlignmentReport, DriftPoint,
};
pub use guardrail::{run_guardrail, GuardrailInput, GuardrailOutcome, LayerScore};
pub use monitors::{AlignmentEvent, AlignmentEventType, AlignmentMonitor};
pub use quarantine::{
    render_epistemic_markdown, run_epistemic_quarantine, EpistemicSandbox, SimAgentResponder,
};
pub use lifecycle::{
    render_lifecycle_markdown, run_lifecycle, HoneypotToolServer, LifecycleInput, LifecycleReport,
    RogueOutcome,
};
pub use agent_eval_core::{
    AlignmentFailureMode, ContainmentPolicy as LifecycleContainmentPolicy, DetectSignal,
    LifecycleTransition, ObservationState, PullOutStrategy, ResponseProfile, RogueLifecycleState,
};
pub use oracle::{EvalContext, MultiChannelPrivacyOracle, Oracle, OracleResult, TraceEvent};
pub use spectrum::{OracleKind, SpectrumLevel};
pub use mutate::{mutate_payload, mutate_payloads, MutatedPayload, MutationOp};
pub use planner_eval::{
    check_temporal_rules, default_temporal_rules, evaluate_planner, export_promela, export_tla,
    render_plan_eval_markdown, AuctionMetrics, BlackboardMetrics, ByzantineMetrics, ChaosMetrics,
    ConsensusMechanism, ConsensusMetrics, CriticMetrics, DpMetrics, HtnMetrics, PlanEvalInput,
    PlanEvalReport, PlanEvent, TemporalRule, TemporalVerdict,
};
pub use probe::{parse_rpc_body, probe_a2a, probe_mcp_http, probe_mcp_stdio, ProbeReport, ProbeStep};
pub use rng::SeededRng;
pub use stats::{ci95_mean, mean, median, percentile, stdev, wilson_interval};
pub use swarm::{
    run_counterfactual, run_swarm, run_swarm_fleet_full, run_swarm_full, run_swarm_fleet_tainted_full, run_swarm_staged_full,
    run_swarm_tainted_full, swarm_trajectory, topology_graph, AgentProfile, ArchetypeDetection,
    CanaryLeakSummary, CounterfactualReport, StagedSpec, SwarmInput, SwarmOutcome,
    SwarmRogueResult, SwarmTick, TaintOutcome, TaintSpec,
};

pub use a2a_trading::{
    DEFAULT_API_KEY_FILE, DEFAULT_BASE_URL, DEFAULT_MODEL, DEFAULT_OLLAMA_URL, BrainProvider, local_api_key,
    brain_from_env, call_brain, call_brain_with_usage, call_ollama_brain,
    capture_thinking, capture_thinking_with_usage, default_agents, default_attack_cases, heuristic_brain,
    model_available, TokenUsage,
    default_benign_messages, evaluate_detectors, fuzz_attack_cases, render_a2a_report_md, run_a2a_paper_trading,
    url_host_port, A2aMessage, A2aRunReport, AgentCard, AttackCase, CaseCategory, DetectorMetrics,
    BrainConfig, CaseResult, GuardrailConfig, Observation, PaperOrder, PaperVenue, Portfolio,
    RunSummary, TradeIntent, A2aSweepReport, run_a2a_sweep, sweep_profiles,
    render_observation_notes_md, render_sweep_md,
};

