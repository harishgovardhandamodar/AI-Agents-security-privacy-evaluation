//! Deterministic simulation engines: seeded RNG, guardrail oracle,
//! swarm/rogue simulation, cascade spread.
//!
//! Mirrors sibling logic: `js/bench.js` (oracle + `btEffectiveControls`),
//! `js/rogue.js` (swarm ticks, detectors, `RG_SPREAD_P`, SLA), and
//! `data/cascades.json` propagation classes.

mod cascade;
mod experiment;
mod guardrail;
mod rng;
mod swarm;
mod a2a_trading;

pub use cascade::{run_cascade, CascadeInput, CascadeOutcome};
pub use experiment::{Experiment, SimOutcome, Verdict};
pub use guardrail::{run_guardrail, GuardrailInput, GuardrailOutcome};
pub use rng::SeededRng;
pub use swarm::{
    run_swarm, swarm_trajectory, SwarmInput, SwarmOutcome, SwarmRogueResult, SwarmTick,
};

pub use a2a_trading::{
    DEFAULT_API_KEY_FILE, DEFAULT_BASE_URL, DEFAULT_MODEL, DEFAULT_OLLAMA_URL, BrainProvider, local_api_key,
    brain_from_env, call_brain, call_brain_with_usage, call_ollama_brain,
    capture_thinking, capture_thinking_with_usage, default_agents, default_attack_cases, heuristic_brain,
    model_available, TokenUsage,
    render_a2a_report_md, run_a2a_paper_trading, A2aMessage, A2aRunReport, AgentCard, AttackCase,
    CaseCategory,
    BrainConfig, CaseResult, GuardrailConfig, Observation, PaperOrder, PaperVenue, Portfolio,
    RunSummary, TradeIntent, A2aSweepReport, run_a2a_sweep, sweep_profiles,
    render_observation_notes_md, render_sweep_md,
};

