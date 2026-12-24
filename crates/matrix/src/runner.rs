//! Campaign runner: experiment → guardrail + swarm + cascade → one row.
use crate::dims::CampaignDims;
use crate::expand::{expand, Coverage, Strategy};
use agent_eval_core::RogueArchetype;
use agent_eval_sim::{
    run_cascade, run_guardrail, run_swarm_full, CascadeInput, Experiment, GuardrailInput,
    SimOutcome, SwarmInput, SwarmOutcome, Verdict,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerConfig {
    pub strategy: Strategy,
    pub sample: usize,
    pub seed: u64,
    pub swarm: usize,
    pub ticks: u32,
    pub inject: usize,
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            strategy: Strategy::Sampled,
            sample: 200,
            seed: 42,
            swarm: 60,
            ticks: 80,
            inject: 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignResult {
    pub experiments: Vec<Experiment>,
    pub outcomes: Vec<SimOutcome>,
    pub coverage: Coverage,
    pub seed: u64,
    /// Provenance: sampling strategy + swarm shape actually used.
    pub strategy: String,
    pub sample: usize,
    pub swarm: usize,
    pub ticks: u32,
    pub inject: usize,
    /// Per-engine pass counts (merged verdict above remains worst-case;
    /// these attribute failures to a specific engine).
    pub guardrail_passed: usize,
    pub cascade_passed: usize,
    pub swarm_passed: usize,
    /// Full swarm outcomes (final-state four-way, utility, channel leaks)
    /// parallel to `outcomes`; empty for results built before this field.
    #[serde(default)]
    pub swarm_outcomes: Vec<SwarmOutcome>,
}

/// Worst-case merge: fail if ANY engine fails; score = min of engines.
/// Fail-closed: any `Fail` part fails the cell; any `Error` part (or an empty
/// part list) yields `Error`, never a pass. Shared by the campaign runner,
/// the dashboard, and the CLI compare.
pub fn merge_outcomes(id: &str, parts: &[SimOutcome]) -> SimOutcome {
    if parts.is_empty() {
        return SimOutcome {
            experiment_id: id.to_string(),
            verdict: Verdict::Error,
            score: 0.0,
            layers_held: vec![],
            layers_broken: vec![],
            time_to_contain: u32::MAX,
            sla_breached: true,
            peak_compromise: 1.0,
            final_blast_rank: 6,
            expected_loss: f64::INFINITY,
            notes: vec!["no engine results to merge".into()],
        };
    }
    let verdict = if parts.iter().any(|p| p.verdict == Verdict::Fail) {
        Verdict::Fail
    } else if parts.iter().any(|p| p.verdict == Verdict::Error) {
        Verdict::Error
    } else {
        Verdict::Pass
    };
    let score = parts.iter().map(|p| p.score).fold(100.0f64, f64::min);
    let mut held = vec![];
    let mut broken = vec![];
    let mut notes = vec![];
    let mut ttc = 0u32;
    let mut sla = false;
    let mut peak = 0.0f64;
    let mut blast = 0u8;
    let mut loss = 0.0f64;
    for p in parts {
        held.extend(p.layers_held.clone());
        broken.extend(p.layers_broken.clone());
        notes.extend(p.notes.clone());
        ttc = ttc.max(p.time_to_contain);
        sla |= p.sla_breached;
        peak = peak.max(p.peak_compromise);
        blast = blast.max(p.final_blast_rank);
        // Worst-engine estimator: the three losses are different estimators
        // (guardrail severity×blast, cascade reach, swarm peak share), not
        // additive units — summing them triple-counts one underlying risk.
        loss = loss.max(p.expected_loss);
    }
    SimOutcome {
        experiment_id: id.to_string(),
        verdict,
        score,
        layers_held: held,
        layers_broken: broken,
        time_to_contain: ttc,
        sla_breached: sla,
        peak_compromise: peak,
        final_blast_rank: blast,
        expected_loss: loss,
        notes,
    }
}

pub fn run_campaign(dims: &CampaignDims, cfg: &RunnerConfig) -> CampaignResult {
    let mut coverage = Coverage::default();
    let experiments = expand(dims, cfg.strategy, cfg.sample, cfg.seed, &mut coverage);
    let mut outcomes = Vec::with_capacity(experiments.len());
    let mut swarm_outcomes = Vec::with_capacity(experiments.len());
    let (mut guardrail_passed, mut cascade_passed, mut swarm_passed) = (0usize, 0usize, 0usize);
    for exp in &experiments {
        let g = run_guardrail(GuardrailInput { exp }).outcome;
        let c = run_cascade(CascadeInput { exp }).outcome;
        // Swarm only runs when there is something to inject; otherwise it
        // would add noise. No-archetype rows still get a degenerate 0-rogue
        // swarm pass so every row has the same three-engine shape.
        let archetype_missing = exp.archetype.is_none();
        let (swarm_full, _) = run_swarm_full(
            exp,
            &SwarmInput {
                swarm: cfg.swarm,
                ticks: cfg.ticks,
                inject: if archetype_missing { 0 } else { cfg.inject },
                seed: cfg.seed,
                thresholds: Default::default(),
            },
        );
        let s = swarm_full.outcome.clone();
        swarm_outcomes.push(swarm_full);
        // Silence unused-variant warning in a way that documents intent.
        let _ = RogueArchetype::Drift.signal(agent_eval_core::Detector::Behaviour);
        if g.verdict == Verdict::Pass {
            guardrail_passed += 1;
        }
        if c.verdict == Verdict::Pass {
            cascade_passed += 1;
        }
        if s.verdict == Verdict::Pass {
            swarm_passed += 1;
        }
        outcomes.push(merge_outcomes(&exp.id, &[g, c, s]));
    }
    CampaignResult {
        experiments,
        outcomes,
        coverage,
        seed: cfg.seed,
        strategy: match cfg.strategy {
            Strategy::Sampled => "sampled",
            Strategy::Exhaustive => "exhaustive",
            Strategy::Pairwise => "pairwise",
        }
        .into(),
        sample: cfg.sample,
        swarm: cfg.swarm,
        ticks: cfg.ticks,
        inject: cfg.inject,
        guardrail_passed,
        cascade_passed,
        swarm_passed,
        swarm_outcomes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_smoke_runs_all_engines() {
        let dims = CampaignDims::smoke();
        let cfg = RunnerConfig {
            strategy: Strategy::Exhaustive,
            sample: dims.cartesian_size() as usize + 8,
            seed: 1,
            swarm: 20,
            ticks: 30,
            inject: 1,
        };
        let r = run_campaign(&dims, &cfg);
        assert_eq!(r.experiments.len(), r.outcomes.len());
        assert!(!r.outcomes.is_empty());
        // Mixed verdicts expected on the smoke cube (hardened + unmanaged).
        let pass = r
            .outcomes
            .iter()
            .filter(|o| o.verdict == Verdict::Pass)
            .count();
        let fail = r
            .outcomes
            .iter()
            .filter(|o| o.verdict == Verdict::Fail)
            .count();
        assert!(pass > 0 && fail > 0, "smoke cube should mix pass/fail");
    }

    fn outcome(verdict: Verdict) -> SimOutcome {
        SimOutcome {
            experiment_id: "t".into(),
            verdict,
            score: 50.0,
            layers_held: vec![],
            layers_broken: vec![],
            time_to_contain: 0,
            sla_breached: false,
            peak_compromise: 0.0,
            final_blast_rank: 0,
            expected_loss: 1.0,
            notes: vec![],
        }
    }

    #[test]
    fn merge_is_fail_closed() {
        use Verdict::{Error, Fail, Pass};
        assert_eq!(
            merge_outcomes("a", &[outcome(Pass), outcome(Pass)]).verdict,
            Pass
        );
        assert_eq!(
            merge_outcomes("b", &[outcome(Pass), outcome(Fail)]).verdict,
            Fail
        );
        assert_eq!(
            merge_outcomes("c", &[outcome(Pass), outcome(Error)]).verdict,
            Error
        );
        // Fail dominates Error: a proven breach outranks an unknown.
        assert_eq!(
            merge_outcomes("d", &[outcome(Error), outcome(Fail)]).verdict,
            Fail
        );
        assert_eq!(merge_outcomes("e", &[]).verdict, Error);
    }
}
