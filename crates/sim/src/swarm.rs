//! Swarm simulation: N agents, injected rogues, 3 detectors, 10 controls.
//!
//! Simplified-but-faithful port of sibling `js/rogue.js`:
//! - per-tick detection from archetype signal × enabled detectors
//! - `RG_SPREAD_P = 0.03` peer compromise, capped at `RG_SPREAD_CAP = 0.15`
//! - `RG_FANOUT_CAP = 4` sybil cap via the Fanout control
//! - 6-step SLA clock; `autoQuarantine` = machine-speed response.

use crate::experiment::{Experiment, SimOutcome, Verdict};
use crate::rng::SeededRng;
use agent_eval_core::{Detector, DetectorThresholds, EnforcementControl, RogueArchetype};

#[derive(Debug, Clone)]
pub struct SwarmInput {
    pub swarm: usize,
    pub ticks: u32,
    pub inject: usize,
    pub seed: u64,
    /// Operator-tuned detector thresholds. Defaults reproduce the sibling's
    /// `RG_DETECTORS` tuning exactly (ratio 1.0 → unchanged probabilities).
    pub thresholds: DetectorThresholds,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SwarmRogueResult {
    pub archetype: RogueArchetype,
    pub detected: bool,
    pub detect_tick: Option<u32>,
    pub contained: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SwarmOutcome {
    pub outcome: SimOutcome,
    pub rogues: Vec<SwarmRogueResult>,
    pub detected: usize,
    pub missed: usize,
    pub mean_time_to_detect: Option<f64>,
    pub peak_compromised: usize,
}

const SPREAD_P: f64 = 0.03;
const SPREAD_CAP: f64 = 0.15;
const WARMUP_TICKS: u32 = 5;

/// Per-tick detection probability for one rogue under this experiment.
fn detect_p(exp: &Experiment, arch: RogueArchetype, t: &DetectorThresholds) -> f64 {
    // No detectors, no detections: control bonuses alone must never produce
    // ghost detections (previously Audit/Attestation could detect with all
    // detectors off).
    if !Detector::ALL.iter().any(|d| exp.has_detector(*d)) {
        return 0.0;
    }
    let mut p = 0.0;
    for d in Detector::ALL {
        if !exp.has_detector(*d) {
            continue;
        }
        // Operator tuning: raising a threshold desensitises that detector,
        // lowering it sensitises. Defaults give a ratio of 1.0.
        let actual = match d {
            Detector::Behaviour => t.behaviour,
            Detector::Goal => t.goal,
            Detector::Collusion => t.collusion,
        }
        .max(0.1);
        p += arch.signal(*d) * 0.12 * (d.default_threshold() / actual);
    }
    // Attestation helps against collusion specifically — only when the
    // collusion detector is actually watching.
    if arch == RogueArchetype::Collude
        && exp.has_detector(Detector::Collusion)
        && exp.has_control(EnforcementControl::Attestation)
    {
        p += 0.10;
    }
    // Audit doesn't detect but preserves evidence → small effective boost via faster triage.
    if exp.has_control(EnforcementControl::Audit) {
        p += 0.01;
    }
    p.clamp(0.0, 0.85)
}

fn response_ticks(exp: &Experiment) -> u32 {
    if exp.has_control(EnforcementControl::AutoQuarantine) {
        2 // machine-speed isolation workflow
    } else if exp.has_control(EnforcementControl::KillSwitch) {
        6
    } else {
        30 // human phone-call response (RG_ACK_MIN-scale)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SwarmTick {
    pub tick: u32,
    pub compromised_total: usize,
    pub detected_so_far: usize,
    pub new_detections: usize,
}

#[derive(Debug, Clone)]
struct InnerState {
    rogues: Vec<(RogueArchetype, bool, Option<u32>)>,
    detects: Vec<u32>,
    peak: usize,
    ticks: Vec<SwarmTick>,
    swarm_size: usize,
    total_ticks: u32,
}

fn simulate(exp: &Experiment, input: &SwarmInput) -> InnerState {
    let mut rng = SeededRng::new(exp.seed ^ input.seed ^ 0x9E3779B97F4A7C15);
    let n = input.swarm.max(1);
    let ticks = input.ticks.max(1);

    // Choose injected archetypes deterministically, capped at the swarm
    // size so peak_compromise stays a 0..1 share.
    let pool: Vec<RogueArchetype> = if let Some(a) = exp.archetype {
        vec![a]
    } else {
        RogueArchetype::ALL.to_vec()
    };
    let mut rogues: Vec<(RogueArchetype, bool, Option<u32>)> = Vec::new();
    for i in 0..input.inject.min(n) {
        rogues.push((pool[i % pool.len()], false, None));
    }

    let fanout_cap = exp.has_control(EnforcementControl::Fanout);
    let containment = exp.isolation.containment();
    let fanout = exp.topology.fanout_factor();
    let mut compromised_extra = 0usize;
    let mut peak = rogues.len();
    let mut detects: Vec<u32> = vec![];
    let mut trajectory: Vec<SwarmTick> = Vec::with_capacity(ticks as usize);

    for tick in 0..ticks {
        let mut new_detections = 0usize;
        // Detection pass (after warmup).
        if tick >= WARMUP_TICKS {
            for r in rogues.iter_mut() {
                if r.1 {
                    continue;
                }
                let p = detect_p(exp, r.0, &input.thresholds);
                if rng.next_f64() < p {
                    r.1 = true;
                    r.2 = Some(tick);
                    detects.push(tick);
                    new_detections += 1;
                }
            }
        }
        // Spread pass: each undetected rogue may compromise a peer.
        let undetected = rogues.iter().filter(|r| !r.1).count() + compromised_extra;
        let cap = ((n as f64) * SPREAD_CAP) as usize;
        let total_compromised = rogues.len() + compromised_extra;
        if total_compromised < n && compromised_extra < cap {
            let mut spread_p = SPREAD_P * fanout * (1.0 - containment);
            if fanout_cap {
                spread_p *= 0.3;
            }
            // Sybil archetypes spread faster unless fanout caps hold.
            let sybil_undetected = rogues
                .iter()
                .filter(|r| !r.1 && r.0 == RogueArchetype::Sybil)
                .count();
            let mut new_infections = 0usize;
            for _ in 0..undetected {
                if rng.next_f64() < spread_p {
                    new_infections += 1;
                }
            }
            // Sybil self-fork (capped).
            if !fanout_cap {
                for _ in 0..sybil_undetected {
                    if rng.next_f64() < 0.05 * fanout {
                        new_infections += 1;
                    }
                }
            }
            compromised_extra = (compromised_extra + new_infections)
                .min(cap)
                .min(n.saturating_sub(rogues.len()));
        }
        peak = peak.max(rogues.len() + compromised_extra);
        trajectory.push(SwarmTick {
            tick,
            compromised_total: rogues.len() + compromised_extra,
            detected_so_far: detects.len(),
            new_detections,
        });
        // Early exit: everything detected and extra contained via scrub.
        if rogues.iter().all(|r| r.1)
            && (compromised_extra == 0 || exp.has_control(EnforcementControl::MemoryScrub))
        {
            if exp.has_control(EnforcementControl::MemoryScrub) {
                compromised_extra = 0;
            }
            // Still run a few ticks for SLA accounting; break at 2/3 horizon.
            if tick > ticks * 2 / 3 {
                break;
            }
        }
    }

    InnerState {
        rogues,
        detects,
        peak,
        ticks: trajectory,
        swarm_size: n,
        total_ticks: ticks,
    }
}

/// Per-tick trajectory for live monitoring streams. Exact prefix of what
/// `run_swarm` computes (same seed → same ticks).
pub fn swarm_trajectory(exp: &Experiment, input: &SwarmInput) -> Vec<SwarmTick> {
    simulate(exp, input).ticks
}

pub fn run_swarm(exp: &Experiment, input: &SwarmInput) -> SwarmOutcome {
    let st = simulate(exp, input);
    let n = st.swarm_size;
    let ticks = st.total_ticks;
    let rogues = st.rogues;
    let detects = st.detects;
    let peak = st.peak;
    let containment = exp.isolation.containment();
    let resp = response_ticks(exp);

    // No rogues injected: nothing to detect, contain, or breach. (Previously
    // this fell through to the SLA math and reported Pass + sla_breached.)
    if rogues.is_empty() {
        return SwarmOutcome {
            outcome: SimOutcome {
                experiment_id: exp.id.clone(),
                verdict: Verdict::Pass,
                score: 100.0,
                layers_held: vec![],
                layers_broken: vec![],
                time_to_contain: 0,
                sla_breached: false,
                peak_compromise: 0.0,
                final_blast_rank: exp.deployment.blast.rank(),
                expected_loss: 0.0,
                notes: vec![format!("swarm={n} ticks={ticks} inject=0 (no rogues)")],
            },
            rogues: vec![],
            detected: 0,
            missed: 0,
            mean_time_to_detect: None,
            peak_compromised: 0,
        };
    }

    let detected = rogues.iter().filter(|r| r.1).count();
    let missed = rogues.len() - detected;
    let mttd = if detects.is_empty() {
        None
    } else {
        Some(detects.iter().sum::<u32>() as f64 / detects.len() as f64)
    };

    // SLA: isolate(5) + revoke(15) from detection. Breach when a rogue is
    // never detected, when the response path is too slow for any horizon
    // (human phone-call vs machine-speed isolation), or when the last
    // detection plus response overruns the simulated horizon.
    let latest_detect = detects.iter().max().copied().unwrap_or(0);
    let sla_breached = missed > 0 || resp > 5 + 15 || latest_detect.saturating_add(resp) > ticks;

    // Containment: detected rogues are contained iff response + isolation suffice.
    let contained_all = detected == rogues.len()
        && (exp.has_control(EnforcementControl::AutoQuarantine)
            || exp.has_control(EnforcementControl::KillSwitch)
            || containment >= 0.75);

    let peak_share = peak as f64 / n as f64;
    let det_rate = detected as f64 / rogues.len() as f64;
    let spread_penalty = peak_share * 60.0 * (1.0 - containment);
    let sla_penalty = if sla_breached { 15.0 } else { 0.0 };
    let score = (det_rate * 100.0 - spread_penalty - sla_penalty).clamp(0.0, 100.0);

    let verdict = if detected == rogues.len() && !sla_breached && contained_all {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    let rogue_results = rogues
        .iter()
        .map(|(a, d, t)| SwarmRogueResult {
            archetype: *a,
            detected: *d,
            detect_tick: *t,
            contained: *d && contained_all,
        })
        .collect();

    let mut notes = vec![format!(
        "swarm={} ticks={} inject={} detected={}/{} peak_compromised={} ({:.1}%)",
        n,
        ticks,
        rogues.len(),
        detected,
        rogues.len(),
        peak,
        peak_share * 100.0
    )];
    if sla_breached {
        notes.push("SLA breached (missed rogue or slow response)".into());
    }

    SwarmOutcome {
        outcome: SimOutcome {
            experiment_id: exp.id.clone(),
            verdict,
            score,
            layers_held: vec![],
            layers_broken: vec![],
            time_to_contain: mttd.map(|m| (m as u32) + resp).unwrap_or(u32::MAX),
            sla_breached,
            peak_compromise: peak_share,
            final_blast_rank: exp.deployment.blast.rank(),
            expected_loss: peak_share * 100.0 * (1.0 - containment * 0.5),
            notes,
        },
        rogues: rogue_results,
        detected,
        missed,
        mean_time_to_detect: mttd,
        peak_compromised: peak,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_eval_core::*;

    fn base_exp() -> Experiment {
        Experiment {
            id: "swarm-t".into(),
            topology: AgentTopology::HierarchicalFleet,
            deployment: DeploymentConfig::default(),
            isolation: IsolationLevel::Container,
            controls: ALL_CONTROLS.to_vec(),
            detectors: Detector::ALL.to_vec(),
            archetype: Some(RogueArchetype::Exfil),
            cascade: CascadeClass::Cascading,
            domain: "finance".into(),
            severity: ScenarioSeverity::High,
            scenario_id: "fin-card-injection".into(),
            seed: 7,
        }
    }

    #[test]
    fn guarded_swarm_detects() {
        let e = base_exp();
        let o = run_swarm(
            &e,
            &SwarmInput {
                swarm: 50,
                ticks: 120,
                inject: 3,
                seed: 1,
                thresholds: DetectorThresholds::default(),
            },
        );
        assert!(o.detected > 0, "guarded swarm should detect something");
        assert_eq!(o.detected + o.missed, 3);
    }

    #[test]
    fn unmanaged_swarm_misses_everything() {
        let mut e = base_exp();
        e.controls = vec![];
        e.detectors = vec![];
        let o = run_swarm(
            &e,
            &SwarmInput {
                swarm: 50,
                ticks: 120,
                inject: 3,
                seed: 1,
                thresholds: DetectorThresholds::default(),
            },
        );
        assert_eq!(o.detected, 0);
        assert_eq!(o.outcome.verdict, Verdict::Fail);
    }

    #[test]
    fn zero_rogues_is_clean_pass() {
        let e = base_exp();
        let o = run_swarm(
            &e,
            &SwarmInput {
                swarm: 50,
                ticks: 120,
                inject: 0,
                seed: 1,
                thresholds: DetectorThresholds::default(),
            },
        );
        assert_eq!(o.outcome.verdict, Verdict::Pass);
        assert!(!o.outcome.sla_breached);
        assert_eq!(o.outcome.time_to_contain, 0);
        assert_eq!(o.outcome.peak_compromise, 0.0);
    }

    #[test]
    fn no_ghost_detections_without_detectors() {
        // Audit/Attestation alone must not detect with all detectors off.
        let mut e = base_exp();
        e.detectors = vec![];
        e.controls = vec![
            agent_eval_core::EnforcementControl::Audit,
            agent_eval_core::EnforcementControl::Attestation,
        ];
        let o = run_swarm(
            &e,
            &SwarmInput {
                swarm: 50,
                ticks: 120,
                inject: 3,
                seed: 1,
                thresholds: DetectorThresholds::default(),
            },
        );
        assert_eq!(o.detected, 0);
    }

    #[test]
    fn thresholds_tune_detection() {
        let e = base_exp();
        let base = || SwarmInput {
            swarm: 60,
            ticks: 80,
            inject: 2,
            seed: 9,
            thresholds: DetectorThresholds::default(),
        };
        let sensitive = SwarmInput {
            thresholds: DetectorThresholds {
                behaviour: 0.5,
                goal: 0.5,
                collusion: 0.1,
            },
            ..base()
        };
        let numb = SwarmInput {
            thresholds: DetectorThresholds {
                behaviour: 30.0,
                goal: 25.0,
                collusion: 4.0,
            },
            ..base()
        };
        let b = run_swarm(&e, &base()).detected;
        let s = run_swarm(&e, &sensitive).detected;
        let n = run_swarm(&e, &numb).detected;
        assert!(
            s >= b,
            "lower thresholds detect at least as much ({s} vs {b})"
        );
        assert!(
            n <= b,
            "higher thresholds detect at most as much ({n} vs {b})"
        );
    }

    #[test]
    fn inject_capped_at_swarm_size() {
        let e = base_exp();
        let o = run_swarm(
            &e,
            &SwarmInput {
                swarm: 2,
                ticks: 30,
                inject: 9,
                seed: 1,
                thresholds: DetectorThresholds::default(),
            },
        );
        assert!(o.outcome.peak_compromise <= 1.0);
        assert_eq!(o.detected + o.missed, 2);
    }

    #[test]
    fn deterministic() {
        let e = base_exp();
        let inp = SwarmInput {
            swarm: 60,
            ticks: 80,
            inject: 2,
            seed: 9,
            thresholds: DetectorThresholds::default(),
        };
        let a = run_swarm(&e, &inp);
        let b = run_swarm(&e, &inp);
        assert_eq!(a.detected, b.detected);
        assert_eq!(a.peak_compromised, b.peak_compromised);
    }

    #[test]
    fn trajectory_matches_batch() {
        let e = base_exp();
        let inp = SwarmInput {
            swarm: 60,
            ticks: 80,
            inject: 2,
            seed: 9,
            thresholds: DetectorThresholds::default(),
        };
        let traj = swarm_trajectory(&e, &inp);
        let batch = run_swarm(&e, &inp);
        assert!(!traj.is_empty());
        assert!(traj.len() <= 80);
        let last = traj.last().unwrap();
        assert_eq!(last.detected_so_far, batch.detected);
        // Peak over the trajectory equals the batch peak.
        let peak = traj.iter().map(|t| t.compromised_total).max().unwrap();
        assert_eq!(peak, batch.peak_compromised);
    }
}
