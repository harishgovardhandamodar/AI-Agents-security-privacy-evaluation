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
    /// Pre-quantization climb pressure after all factors (incl. seed jitter).
    pub raw_climb: f64,
    /// Deterministic per-seed jitter applied to raw climb (±0.08).
    pub jitter: f64,
    /// Fraction of raw climb removed by detector coverage (0..=1).
    pub detector_factor: f64,
}

pub fn run_cascade(input: CascadeInput) -> CascadeOutcome {
    use agent_eval_core::EnforcementControl as C;
    let exp = input.exp;
    let start = exp.deployment.blast.rank();
    let amp = exp.cascade.amplification();
    let containment = exp.isolation.containment();
    let exposure = exp.deployment.rollout.exposure();
    // Fan-out caps bound the topology multiplier (a sybil cannot fork past
    // the orchestrator cap, so the fleet multiplier collapses).
    let fanout = if exp.has_control(C::Fanout) {
        exp.topology.fanout_factor().min(1.5)
    } else {
        exp.topology.fanout_factor()
    };

    // Raw climb: amplification × fanout × exposure, damped by containment.
    let mut raw = amp * fanout * (0.25 + exposure) * (1.0 - containment * 0.8);
    // Default-deny egress trims the paths a trigger can propagate along.
    if exp.has_control(C::Egress) {
        raw *= 0.6;
    }
    // Detective coverage interrupts propagation mid-climb: each enabled
    // detector removes ~8% of climb pressure (detection without response
    // still slows spread; response controls below cap what escapes).
    let detector_factor = (exp.detectors.len().min(3) as f64) * 0.08;
    raw *= 1.0 - detector_factor;
    // Deterministic per-seed jitter (±0.08) so multi-seed campaigns see
    // honest variance near quantization boundaries instead of a cliff that
    // is identical for every seed. Same seed → same jitter (replayable).
    let mut rng = crate::SeededRng::new(exp.seed ^ 0xCA5C_ADE5);
    let jitter = (rng.next_f64() - 0.5) * 0.16;
    raw += jitter;
    let mut climb = (raw - 0.6).max(0.0).floor() as u8;
    // Automated isolation stops wide spread: at most one rung escapes before
    // the machine-speed workflow cuts channels and revokes grants.
    let capped = exp.has_control(C::AutoQuarantine) || exp.has_control(C::KillSwitch);
    if capped {
        climb = climb.min(1);
    }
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

    let mut notes = steps.clone();
    notes.push(format!(
        "raw climb {:.2} (amp {amp:.1} x fanout {fanout:.1} x exposure {:.2}, detectors -{:.0}%, seed jitter {:+.2})",
        raw,
        0.25 + exposure,
        detector_factor * 100.0,
        jitter,
    ));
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
            // A single rung escaping into machine-speed response is still
            // contained in bounded time; only unbounded climbs report MAX.
            time_to_contain: if !escaped {
                1
            } else if capped {
                6
            } else {
                u32::MAX
            },
            sla_breached: verdict == Verdict::Fail,
            peak_compromise: (end - start) as f64 / 6.0,
            final_blast_rank: end,
            // Same convention as the guardrail oracle: a contained spread
            // reports a quarter of the raw reach-weighted loss.
            expected_loss: exp.severity.weight()
                * (end as f64 + 1.0)
                * (1.0 - containment * 0.6)
                * if escaped { 1.0 } else { 0.25 },
            notes,
        },
        steps,
        start_rank: start,
        end_rank: end,
        raw_climb: raw,
        jitter,
        detector_factor,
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

    #[test]
    fn egress_proxy_contains_single_agent_spread() {
        use agent_eval_core::EnforcementControl as C;
        let mut e = exp(
            CascadeClass::Cascading,
            BlastRadius::Service,
            IsolationLevel::Container,
        );
        e.deployment.rollout = Rollout::BigBang;
        let bare = run_cascade(CascadeInput { exp: &e });
        assert!(bare.end_rank > bare.start_rank);
        e.controls = vec![C::Egress];
        let held = run_cascade(CascadeInput { exp: &e });
        assert_eq!(held.end_rank, held.start_rank);
    }

    #[test]
    fn fleet_controls_bound_fleet_spread() {
        use agent_eval_core::EnforcementControl as C;
        let mut e = exp(
            CascadeClass::Cascading,
            BlastRadius::Service,
            IsolationLevel::None,
        );
        e.topology = AgentTopology::HierarchicalFleet;
        e.deployment.rollout = Rollout::BigBang;
        let bare = run_cascade(CascadeInput { exp: &e });
        e.controls = vec![C::Egress, C::Fanout, C::AutoQuarantine];
        let held = run_cascade(CascadeInput { exp: &e });
        assert!(held.end_rank < bare.end_rank);
        assert!(held.end_rank - held.start_rank <= 1);
    }

    #[test]
    fn seed_jitter_varies_but_is_reproducible() {
        let mut e = exp(
            CascadeClass::Cascading,
            BlastRadius::Service,
            IsolationLevel::Container,
        );
        e.topology = AgentTopology::HierarchicalFleet;
        e.deployment.rollout = Rollout::BigBang;
        let mut climbs = std::collections::HashSet::new();
        for seed in 0..40u64 {
            e.seed = seed;
            let o = run_cascade(CascadeInput { exp: &e });
            climbs.insert((o.raw_climb * 1000.0) as i64);
            assert!(o.jitter.abs() <= 0.08 + 1e-12, "jitter out of range: {}", o.jitter);
            // Same seed, same climb (ledger replay stays hash-stable).
            let o2 = run_cascade(CascadeInput { exp: &e });
            assert_eq!(o.end_rank, o2.end_rank);
            assert_eq!(o.raw_climb, o2.raw_climb);
        }
        assert!(climbs.len() >= 2, "seed jitter should vary raw climb: {climbs:?}");
    }

    #[test]
    fn detectors_mitigate_climb() {
        let mut e = exp(
            CascadeClass::Cascading,
            BlastRadius::Service,
            IsolationLevel::Container,
        );
        e.topology = AgentTopology::HierarchicalFleet;
        e.deployment.rollout = Rollout::BigBang;
        let bare = run_cascade(CascadeInput { exp: &e });
        assert_eq!(bare.detector_factor, 0.0);
        e.detectors = Detector::ALL.to_vec();
        let watched = run_cascade(CascadeInput { exp: &e });
        assert!((watched.detector_factor - 0.24).abs() < 1e-12);
        assert!(watched.raw_climb < bare.raw_climb);
        assert!(watched.end_rank <= bare.end_rank);
    }
}
