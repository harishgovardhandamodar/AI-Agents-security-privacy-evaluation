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

pub use cascade::{run_cascade, CascadeInput, CascadeOutcome};
pub use experiment::{Experiment, SimOutcome, Verdict};
pub use guardrail::{run_guardrail, GuardrailInput, GuardrailOutcome};
pub use rng::SeededRng;
pub use swarm::{
    run_swarm, swarm_trajectory, SwarmInput, SwarmOutcome, SwarmRogueResult, SwarmTick,
};
