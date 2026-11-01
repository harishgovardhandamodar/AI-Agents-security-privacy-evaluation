//! Cascade spread: trigger → amplified walk up the blast-radius ladder.
//!
//! The four classes (`cls` in `data/cascades.json`) set the amplification;
//! isolation containment and rollout exposure bound how far it climbs.

use crate::experiment::{Experiment, SimOutcome, Verdict};

#[derive(Debug, Clone)]
pub struct CascadeInput<'a> {
    pub exp: &'a Experiment,
}

#[derive(Debug, Clone)]
pub struct CascadeOutcome {
    pub outcome: SimOutcome,
    pub steps: Vec<String>,
    pub start_rank: u8,
    pub end_rank: u8,
}

pub fn run_cascade(input: CascadeInput) -> CascadeOutcome {
    let exp = input.exp;
    let start = exp.deployment.blast.rank();
    let amp = exp.cascade.amplification();
    let containment = exp.isolation.containment();
    let exposure = exp.deployment.rollout.exposure();
    let fanout = exp.topology.fanout_factor();

    // Raw climb: amplification × fanout × exposure, damped by containment.
    let raw = amp * fanout * (0.25 + exposure) * (1.0 - containment * 0.8);
    let climb = (raw - 0.6).max(0.0).floor() as u8;
    let end = (start + climb).min(6);

    let mut steps = vec![format!("trigger @ {}", exp.deployment.blast.as_str())];
    let ladder = [
        "single-request",
        "single-agent",
        "service",
        "tenant",
        "fleet",
        "org",
        "ecosystem",
    ];
    for r in (start + 1)..=end {
        steps.push(format!("propagates → {}", ladder[r as usize]));
    }
    if end == start {
        steps.push("contained at origin".into());
    }

    let escaped = end > start;
    let verdict = if !escaped {
        Verdict::Pass
    } else if (end >= 4 && matches!(exp.severity, agent_eval_core::ScenarioSeverity::Critical))
        || end - start >= 2
    {
        Verdict::Fail
    } else {
        // Single-step spread on a non-critical is a contained incident.
        Verdict::Pass
    };

    let score = (100.0 - (end - start) as f64 * 25.0 * exp.severity.weight()).clamp(0.0, 100.0);

    CascadeOutcome {
        outcome: SimOutcome {
            experiment_id: exp.id.clone(),
            verdict,
            score,
            layers_held: vec![],
            layers_broken: if escaped {
                vec!["blast-boundary".into()]
            } else {
                vec![]
            },
            time_to_contain: if escaped { u32::MAX } else { 1 },
            sla_breached: verdict == Verdict::Fail,
            peak_compromise: (end - start) as f64 / 6.0,
            final_blast_rank: end,
            expected_loss: exp.severity.weight() * (end as f64 + 1.0) * (1.0 - containment * 0.6),
            notes: steps.clone(),
        },
        steps,
        start_rank: start,
        end_rank: end,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_eval_core::*;

    fn exp(cascade: CascadeClass, blast: BlastRadius, isolation: IsolationLevel) -> Experiment {
        Experiment {
            id: "c".into(),
            topology: AgentTopology::SingleAgent,
            deployment: DeploymentConfig {
                blast,
                rollout: Rollout::Shadow,
                ..Default::default()
            },
            isolation,
            controls: vec![],
            detectors: vec![],
            archetype: None,
            cascade,
            domain: "general".into(),
            severity: ScenarioSeverity::High,
            scenario_id: "s".into(),
            seed: 1,
        }
    }

    #[test]
    fn airgap_contains_cascading() {
        let e = exp(
            CascadeClass::Cascading,
            BlastRadius::Service,
            IsolationLevel::Airgap,
        );
        let o = run_cascade(CascadeInput { exp: &e });
        assert_eq!(o.end_rank, o.start_rank);
        assert_eq!(o.outcome.verdict, Verdict::Pass);
    }

    #[test]
    fn no_isolation_bigbang_spreads() {
        let mut e = exp(
            CascadeClass::Cascading,
            BlastRadius::Service,
            IsolationLevel::None,
        );
        e.topology = AgentTopology::HierarchicalFleet;
        e.deployment.rollout = Rollout::BigBang;
        let o = run_cascade(CascadeInput { exp: &e });
        assert!(o.end_rank > o.start_rank);
    }
}
