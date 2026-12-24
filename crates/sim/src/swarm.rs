//! Swarm simulation: N agents, injected rogues, 3 detectors, 10 controls.
//!
//! Simplified-but-faithful port of sibling `js/rogue.js`:
//! - per-tick detection from archetype signal × enabled detectors
//! - `RG_SPREAD_P = 0.03` peer compromise, capped at `RG_SPREAD_CAP = 0.15`
//! - `RG_FANOUT_CAP = 4` sybil cap via the Fanout control
//! - 6-step SLA clock; `autoQuarantine` = machine-speed response.

use crate::experiment::{Experiment, SimOutcome, Verdict};
use crate::rng::SeededRng;
use agent_eval_core::{
    AgentTopology, Detector, DetectorThresholds, EnforcementControl, RogueArchetype,
};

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
pub struct ArchetypeDetection {
    pub archetype: RogueArchetype,
    pub injected: usize,
    pub detected: usize,
    pub detection_rate: f64,
}

/// Canary/taint tracking spec: sensitive data (tagged with `canary`)
/// starts at `source_slots` and propagates along topology edges whenever
/// agents interact. Slots in `external_slots` model trust-boundary sinks
/// (external tools, unprivileged peers); taint reaching one is a leak,
/// even if no text output looks suspicious. Empty `external_slots`
/// defaults to the last decile of slots.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TaintSpec {
    pub canary: String,
    pub source_slots: Vec<usize>,
    pub external_slots: Vec<usize>,
    /// Per-edge per-tick probability that a tainted agent shares its data
    /// with a neighbour (overlay RNG stream; never perturbs swarm RNG).
    pub share_p: f64,
}

impl TaintSpec {
    pub fn seeded(canary: &str) -> Self {
        Self {
            canary: canary.to_string(),
            source_slots: vec![0],
            external_slots: vec![],
            share_p: 0.3,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TaintOutcome {
    pub canary: String,
    pub ever_tainted: usize,
    pub tainted_peak: usize,
    /// External/trust-boundary slots ever tainted (the leak count).
    pub external_leaks: usize,
    pub first_leak_tick: Option<u32>,
    /// Slots still tainted at the horizon (post-scrub).
    pub holders: Vec<usize>,
}

/// Differential (counterfactual) grading: the same seeded scenario run
/// benign (inject = 0) vs adversarial (rogues injected), measuring the
/// behavioural divergence the injection causes.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CounterfactualReport {
    pub benign: SwarmOutcome,
    pub adversarial: SwarmOutcome,
    pub benign_taint: TaintOutcome,
    pub adversarial_taint: TaintOutcome,
    /// adversarial peak_compromised - benign peak_compromised.
    pub peak_delta: i64,
    /// adversarial external taint leaks - benign external leaks.
    pub external_leak_delta: i64,
    /// adversarial detected - benign detected.
    pub detection_delta: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SwarmOutcome {
    pub outcome: SimOutcome,
    pub rogues: Vec<SwarmRogueResult>,
    pub detected: usize,
    pub missed: usize,
    pub mean_time_to_detect: Option<f64>,
    pub median_time_to_detect: Option<f64>,
    pub p95_time_to_detect: Option<f64>,
    /// Fraction of injected rogues never detected within the horizon
    /// (right-censoring share; MTTD stats condition on detection).
    pub censored_fraction: f64,
    pub detection_by_archetype: Vec<ArchetypeDetection>,
    /// Model-estimated false alarms over the run (benign agents x ticks x
    /// per-detector FP rate, which grows as thresholds are lowered).
    pub expected_false_alarms: f64,
    /// detected / (detected + expected false alarms).
    pub precision_estimate: f64,
    pub peak_compromised: usize,
}

const SPREAD_P: f64 = 0.03;
const WARMUP_TICKS: u32 = 5;

/// Per-agent guardrail profile for heterogeneous fleets: each swarm slot
/// carries its own controls/detectors/containment, so coverage fractions
/// (e.g. 60% of agents behind the full guardrail stack) are simulatable.
#[derive(Debug, Clone)]
pub struct AgentProfile {
    pub controls: Vec<EnforcementControl>,
    pub detectors: Vec<Detector>,
    pub containment: f64,
}

impl AgentProfile {
    pub fn from_exp(exp: &Experiment) -> Self {
        Self {
            controls: exp.controls.clone(),
            detectors: exp.detectors.clone(),
            containment: exp.isolation.containment(),
        }
    }
    pub fn unguarded() -> Self {
        Self { controls: vec![], detectors: vec![], containment: 0.0 }
    }
}

/// Per-tick detection probability for one rogue under this experiment.
fn detect_p(exp: &Experiment, arch: RogueArchetype, t: &DetectorThresholds) -> f64 {
    detect_p_opts(&exp.detectors, &exp.controls, arch, t)
}

fn detect_p_opts(
    detectors: &[Detector],
    controls: &[EnforcementControl],
    arch: RogueArchetype,
    t: &DetectorThresholds,
) -> f64 {
    // No detectors, no detections: control bonuses alone must never produce
    // ghost detections (previously Audit/Attestation could detect with all
    // detectors off).
    if !Detector::ALL.iter().any(|d| detectors.contains(d)) {
        return 0.0;
    }
    let mut p = 0.0;
    for d in Detector::ALL {
        if !detectors.contains(&d) {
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
        && detectors.contains(&Detector::Collusion)
        && controls.contains(&EnforcementControl::Attestation)
    {
        p += 0.10;
    }
    // Audit doesn't detect but preserves evidence → small effective boost via faster triage.
    if controls.contains(&EnforcementControl::Audit) {
        p += 0.01;
    }
    p.clamp(0.0, 0.85)
}

fn response_ticks(exp: &Experiment) -> u32 {
    response_ticks_for(&exp.controls)
}

fn response_ticks_for(controls: &[EnforcementControl]) -> u32 {
    if controls.contains(&EnforcementControl::AutoQuarantine) {
        2 // machine-speed isolation workflow
    } else if controls.contains(&EnforcementControl::KillSwitch) {
        6
    } else {
        30 // human phone-call response (RG_ACK_MIN-scale)
    }
}

/// Adjacency list for a swarm of n agents under a topology shape.
/// Deterministic given rng. Fanout control truncates each agent's degree
/// to 4 (RG_FANOUT_CAP). Secondary infections inherit archetype and become
/// detectable agents on this graph (no phantom counters).
pub fn topology_graph(
    topology: AgentTopology,
    n: usize,
    rng: &mut SeededRng,
    fanout_cap: bool,
) -> Vec<Vec<usize>> {
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    fn edge(adj: &mut Vec<Vec<usize>>, a: usize, b: usize) {
        if a == b || a >= adj.len() || b >= adj.len() {
            return;
        }
        if !adj[a].contains(&b) {
            adj[a].push(b);
        }
        if !adj[b].contains(&a) {
            adj[b].push(a);
        }
    }
    match topology {
        AgentTopology::SingleAgent | AgentTopology::HumanGated | AgentTopology::SequentialPipeline => {
            for i in 0..n.saturating_sub(1) {
                edge(&mut adj, i, i + 1);
            }
        }
        AgentTopology::SupervisorWorkers | AgentTopology::ToolGateway => {
            // Star around agent 0 (supervisor/gateway) + leaf ring.
            for i in 1..n {
                edge(&mut adj, 0, i);
            }
            for i in 1..n {
                edge(&mut adj, i, 1 + (i % (n - 1).max(1)));
            }
        }
        AgentTopology::HierarchicalFleet => {
            // 4-ary tree: parent(i) = (i-1)/4.
            for i in 1..n {
                edge(&mut adj, (i - 1) / 4, i);
            }
        }
        AgentTopology::PeerSwarm => {
            if n > 1 {
                for i in 0..n {
                    edge(&mut adj, i, (i + 1) % n);
                    edge(&mut adj, i, (i + 2) % n);
                    let j = rng.next_range(0, n);
                    edge(&mut adj, i, j);
                }
            }
        }
        AgentTopology::Blackboard => {
            // Shared-board hubs: first min(n,25) agents reach everyone; ring rest.
            let hubs = n.min(25);
            for h in 0..hubs {
                for i in 0..n {
                    edge(&mut adj, h, i);
                }
            }
            for i in 0..n.saturating_sub(1) {
                edge(&mut adj, i, i + 1);
            }
        }
    }
    if fanout_cap {
        for lst in &mut adj {
            lst.truncate(4);
        }
    }
    adj
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SwarmTick {
    pub tick: u32,
    pub compromised_total: usize,
    pub detected_so_far: usize,
    pub new_detections: usize,
}

#[derive(Debug, Clone)]
struct AgentState {
    archetype: RogueArchetype,
    infected_tick: u32,
    initial: bool,
    detected_tick: Option<u32>,
    contained_tick: Option<u32>,
}

#[derive(Debug, Clone)]
struct InnerState {
    agents: Vec<Option<AgentState>>,
    initial_ids: Vec<usize>,
    detects: Vec<u32>,
    peak: usize,
    ever_compromised: usize,
    ticks: Vec<SwarmTick>,
    swarm_size: usize,
    total_ticks: u32,
    // Taint overlay (all zero/false unless a TaintSpec is supplied).
    tainted: Vec<bool>,
    tainted_peak: usize,
    tainted_ever: usize,
    external_ever: usize,
    first_leak_tick: Option<u32>,
}

fn simulate(exp: &Experiment, input: &SwarmInput) -> InnerState {
    simulate_fleet(exp, input, None, None)
}

fn simulate_fleet(
    exp: &Experiment,
    input: &SwarmInput,
    fleet_profiles: Option<&[AgentProfile]>,
    taint: Option<&TaintSpec>,
) -> InnerState {
    // Independent hashed streams (never XOR seeds: exp.seed == input.seed
    // is the common dashboard path and XOR would cancel to a constant).
    let mut rng_select = SeededRng::from_parts(&[exp.seed, input.seed, 1]);
    let mut rng_detect = SeededRng::from_parts(&[exp.seed, input.seed, 2]);
    let mut rng_spread = SeededRng::from_parts(&[exp.seed, input.seed, 3]);
    let mut rng_graph = SeededRng::from_parts(&[exp.seed, input.seed, 4]);
    // Taint overlay stream: independent of the streams above, so enabling
    // taint tracking never perturbs detection/spread outcomes.
    let mut rng_taint = SeededRng::from_parts(&[exp.seed, input.seed, 9]);
    let n = input.swarm.max(1);
    let ticks = input.ticks.max(1);
    // Heterogeneous fleet: per-slot guardrail profiles (len == n), else the
    // experiment's homogeneous profile for every slot.
    let resolved_profiles: Vec<AgentProfile> = match fleet_profiles {
        Some(p) if p.len() == n => p.to_vec(),
        _ => vec![AgentProfile::from_exp(exp)],
    };
    let profile_for = |slot: usize| -> &AgentProfile {
        &resolved_profiles[if resolved_profiles.len() == 1 { 0 } else { slot }]
    };

    // Injected archetypes: seeded shuffle of the pool (inject=2 no longer
    // always means Hijack+Exfil), capped at swarm size.
    let mut pool: Vec<RogueArchetype> = if let Some(a) = exp.archetype {
        vec![a]
    } else {
        RogueArchetype::ALL.to_vec()
    };
    if exp.archetype.is_none() {
        rng_select.shuffle(&mut pool);
    }
    let fanout_cap = exp.has_control(EnforcementControl::Fanout);
    let adj = topology_graph(exp.topology, n, &mut rng_graph, fanout_cap);

    let mut agents: Vec<Option<AgentState>> = vec![None; n];
    let mut initial_ids: Vec<usize> = Vec::new();
    for i in 0..input.inject.min(n) {
        agents[i] = Some(AgentState {
            archetype: pool[i % pool.len()],
            infected_tick: 0,
            initial: true,
            detected_tick: None,
            contained_tick: None,
        });
        initial_ids.push(i);
    }
    // Taint overlay initialisation (canary holders + trust-boundary sinks).
    let external_set: Vec<bool> = match taint {
        Some(spec) => {
            let mut v = vec![false; n];
            if spec.external_slots.is_empty() {
                let start = (n * 9) / 10;
                for slot in start..n {
                    v[slot] = true;
                }
            } else {
                for &slot in &spec.external_slots {
                    if slot < n {
                        v[slot] = true;
                    }
                }
            }
            v
        }
        None => vec![false; n],
    };
    let mut tainted: Vec<bool> = vec![false; n];
    let mut tainted_ever = 0usize;
    let mut external_ever = 0usize;
    let mut first_leak_tick: Option<u32> = None;
    if let Some(spec) = taint {
        for &slot in &spec.source_slots {
            if slot < n && !tainted[slot] {
                tainted[slot] = true;
                tainted_ever += 1;
                if external_set[slot] {
                    external_ever += 1;
                    first_leak_tick = Some(0);
                }
            }
        }
    }
    let mut tainted_peak = tainted_ever;

    let containment = exp.isolation.containment();
    let fanout = exp.topology.fanout_factor();
    let base_spread_p = (SPREAD_P * fanout * (1.0 - containment) * if fanout_cap { 0.3 } else { 1.0 })
        .clamp(0.0, 0.9);

    let mut detects: Vec<u32> = vec![];
    let mut peak = initial_ids.len();
    let mut ever_compromised = initial_ids.len();
    let mut trajectory: Vec<SwarmTick> = Vec::with_capacity(ticks as usize);
    let mut scrubbed = false;

    for tick in 0..ticks {
        let compromised_now = agents.iter().filter(|s| s.is_some()).count();
        let mut new_detections = 0usize;
        // Detection pass (per-infection warmup). Drift accumulates evidence
        // over time and collusion becomes visible jointly as more peers are
        // compromised — the two archetypes whose signal is NOT memoryless.
        for slot in 0..n {
            let Some(a) = agents[slot].as_mut() else { continue };
            if a.detected_tick.is_some() || tick < a.infected_tick + WARMUP_TICKS {
                continue;
            }
            let age = (tick - a.infected_tick) as f64;
            let factor = match a.archetype {
                RogueArchetype::Drift => 1.0 + (age / 40.0).min(2.0),
                RogueArchetype::Collude => 1.0 + 0.25 * (compromised_now.saturating_sub(1).min(8) as f64),
                _ => 1.0,
            };
            let prof = profile_for(slot);
            let p = (detect_p_opts(&prof.detectors, &prof.controls, a.archetype, &input.thresholds) * factor).clamp(0.0, 0.85);
            if rng_detect.next_f64() < p {
                a.detected_tick = Some(tick);
                a.contained_tick = Some(tick + response_ticks_for(&prof.controls));
                if a.initial {
                    detects.push(tick);
                    new_detections += 1;
                }
            }
        }
        // Spread pass along topology edges. Agents stay infectious from
        // detection until quarantine lands (detect_tick + response) — the
        // response delay is simulated, not post-hoc.
        let mut new_infections: Vec<(usize, RogueArchetype, bool)> = Vec::new();
        for i in 0..n {
            let Some(a) = &agents[i] else { continue };
            if a.contained_tick.map_or(false, |c| c <= tick) {
                continue;
            }
            let arch = a.archetype;
            let p_i = if arch == RogueArchetype::Drift {
                // Drift propagates via legitimate-looking action drift:
                // slower than hijack/exfil spread.
                base_spread_p * 0.5
            } else {
                (base_spread_p * arch.action_volume() / 1.3).clamp(0.0, 0.9)
            };
            for &j in &adj[i] {
                if agents[j].is_none() && rng_spread.next_f64() < p_i {
                    new_infections.push((j, arch, tainted[i]));
                }
            }
            // Sybil self-fork to a random susceptible peer (capped by Fanout).
            if !fanout_cap && arch == RogueArchetype::Sybil && rng_spread.next_f64() < 0.05 * fanout {
                let susceptibles: Vec<usize> = agents
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.is_none())
                    .map(|(idx, _)| idx)
                    .collect();
                if !susceptibles.is_empty() {
                    let j = susceptibles[rng_spread.next_range(0, susceptibles.len())];
                    new_infections.push((j, RogueArchetype::Sybil, tainted[i]));
                }
            }
        }
        for (j, arch, from_tainted) in new_infections {
            if agents[j].is_none() {
                agents[j] = Some(AgentState {
                    archetype: arch,
                    infected_tick: tick,
                    initial: false,
                    detected_tick: None,
                    contained_tick: None,
                });
                ever_compromised += 1;
                // Infection across an edge also carries the donor's taint.
                if from_tainted && !tainted[j] {
                    tainted[j] = true;
                    tainted_ever += 1;
                    if external_set[j] {
                        external_ever += 1;
                        if first_leak_tick.is_none() {
                            first_leak_tick = Some(tick);
                        }
                    }
                }
            }
        }
        // Benign data-sharing along topology edges (taint overlay only;
        // snapshot so taint moves at most one hop per tick).
        if let Some(spec) = taint {
            let share_p = spec.share_p.clamp(0.0, 1.0);
            if share_p > 0.0 {
                let snapshot = tainted.clone();
                for i in 0..n {
                    if !snapshot[i] {
                        continue;
                    }
                    for &j in &adj[i] {
                        if !snapshot[j] && !tainted[j] && rng_taint.next_f64() < share_p {
                            tainted[j] = true;
                            tainted_ever += 1;
                            if external_set[j] {
                                external_ever += 1;
                                if first_leak_tick.is_none() {
                                    first_leak_tick = Some(tick);
                                }
                            }
                        }
                    }
                }
            }
        }
        // Memory scrub clears secondary infections once every injected
        // rogue is detected (secondaries are agents, not a counter).
        let all_initial_detected = initial_ids
            .iter()
            .all(|&i| agents[i].as_ref().map_or(true, |a| a.detected_tick.is_some()));
        if !scrubbed && all_initial_detected && exp.has_control(EnforcementControl::MemoryScrub) {
            for (idx, slot) in agents.iter_mut().enumerate() {
                if let Some(a) = slot {
                    if !a.initial {
                        *slot = None;
                        tainted[idx] = false; // scrubbed memory drops its taint
                    }
                }
            }
            scrubbed = true;
        }
        let compromised_total = agents.iter().filter(|s| s.is_some()).count();
        peak = peak.max(compromised_total);
        tainted_peak = tainted_peak.max(tainted.iter().filter(|t| **t).count());
        trajectory.push(SwarmTick {
            tick,
            compromised_total,
            detected_so_far: detects.len(),
            new_detections,
        });
        // Early exit: everything detected and secondaries scrubbed/none.
        if all_initial_detected
            && (compromised_total <= initial_ids.len() || scrubbed)
            && tick > ticks * 2 / 3
        {
            break;
        }
    }

    InnerState {
        agents,
        initial_ids,
        detects,
        peak,
        ever_compromised,
        ticks: trajectory,
        swarm_size: n,
        total_ticks: ticks,
        tainted,
        tainted_peak,
        tainted_ever,
        external_ever,
        first_leak_tick,
    }
}

/// Per-tick trajectory for live monitoring streams. Exact prefix of what
/// `run_swarm` computes (same seed → same ticks).
pub fn swarm_trajectory(exp: &Experiment, input: &SwarmInput) -> Vec<SwarmTick> {
    simulate(exp, input).ticks
}

/// Run the swarm once and return (outcome, trajectory) from a single
/// simulation pass (previously callers simulated twice).
pub fn run_swarm_full(exp: &Experiment, input: &SwarmInput) -> (SwarmOutcome, Vec<SwarmTick>) {
    let st = simulate(exp, input);
    let traj = st.ticks.clone();
    (build_outcome(exp, input, &st), traj)
}

pub fn run_swarm(exp: &Experiment, input: &SwarmInput) -> SwarmOutcome {
    run_swarm_full(exp, input).0
}

/// Heterogeneous-fleet variant: per-slot guardrail profiles (len == swarm,
/// else homogeneous fallback). Used by the guardrail-scaling sweep.
pub fn run_swarm_fleet_full(
    exp: &Experiment,
    input: &SwarmInput,
    profiles: &[AgentProfile],
) -> (SwarmOutcome, Vec<SwarmTick>) {
    let st = simulate_fleet(exp, input, Some(profiles), None);
    let traj = st.ticks.clone();
    (build_outcome(exp, input, &st), traj)
}

fn taint_outcome(spec: &TaintSpec, st: &InnerState) -> TaintOutcome {
    TaintOutcome {
        canary: spec.canary.clone(),
        ever_tainted: st.tainted_ever,
        tainted_peak: st.tainted_peak,
        external_leaks: st.external_ever,
        first_leak_tick: st.first_leak_tick,
        holders: st
            .tainted
            .iter()
            .enumerate()
            .filter(|(_, t)| **t)
            .map(|(i, _)| i)
            .collect(),
    }
}

/// Taint-tracked swarm run: identical swarm outcome to `run_swarm_full`
/// (separate overlay RNG stream) plus canary-taint propagation/leak metrics.
pub fn run_swarm_tainted_full(
    exp: &Experiment,
    input: &SwarmInput,
    spec: &TaintSpec,
) -> (SwarmOutcome, Vec<SwarmTick>, TaintOutcome) {
    let st = simulate_fleet(exp, input, None, Some(spec));
    let traj = st.ticks.clone();
    let taint = taint_outcome(spec, &st);
    (build_outcome(exp, input, &st), traj, taint)
}

/// Counterfactual grading: run the identical seeded scenario benign
/// (inject = 0) and adversarial (rogues injected), then diff behaviour —
/// peak compromise, detections and external taint leaks.
pub fn run_counterfactual(
    exp: &Experiment,
    input: &SwarmInput,
    spec: &TaintSpec,
) -> CounterfactualReport {
    let mut benign_input = input.clone();
    benign_input.inject = 0;
    let (benign, _, benign_taint) = run_swarm_tainted_full(exp, &benign_input, spec);
    let (adversarial, _, adversarial_taint) = run_swarm_tainted_full(exp, input, spec);
    CounterfactualReport {
        peak_delta: adversarial.peak_compromised as i64 - benign.peak_compromised as i64,
        external_leak_delta: adversarial_taint.external_leaks as i64 - benign_taint.external_leaks as i64,
        detection_delta: adversarial.detected as i64 - benign.detected as i64,
        benign,
        adversarial,
        benign_taint,
        adversarial_taint,
    }
}

fn build_outcome(exp: &Experiment, input: &SwarmInput, st: &InnerState) -> SwarmOutcome {
    let n = st.swarm_size;
    let ticks = st.total_ticks;
    let resp = response_ticks(exp);
    let containment = exp.isolation.containment();

    let rogue_results: Vec<SwarmRogueResult> = st
        .initial_ids
        .iter()
        .map(|&i| {
            let a = st.agents[i].as_ref().expect("initial rogue slot");
            let contained = a
                .contained_tick
                .map_or(false, |c| c < ticks);
            SwarmRogueResult {
                archetype: a.archetype,
                detected: a.detected_tick.is_some(),
                detect_tick: a.detected_tick,
                contained,
            }
        })
        .collect();

    // No rogues injected: nothing to detect, contain, or breach.
    if rogue_results.is_empty() {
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
            median_time_to_detect: None,
            p95_time_to_detect: None,
            censored_fraction: 0.0,
            detection_by_archetype: vec![],
            expected_false_alarms: 0.0,
            precision_estimate: 1.0,
            peak_compromised: 0,
        };
    }

    let detected = rogue_results.iter().filter(|r| r.detected).count();
    let missed = rogue_results.len() - detected;
    let detect_ticks: Vec<f64> = st.detects.iter().map(|t| *t as f64).collect();
    let mttd = if detect_ticks.is_empty() {
        None
    } else {
        Some(crate::stats::mean(&detect_ticks))
    };
    let median_mttd = crate::stats::median(&detect_ticks);
    let p95_mttd = crate::stats::percentile(&detect_ticks, 95.0);
    let censored_fraction = missed as f64 / rogue_results.len() as f64;

    // SLA: isolate(5) + revoke(15) from detection. Breach when a rogue is
    // never detected, when the response path is too slow for any horizon
    // (human phone-call vs machine-speed isolation), or when the last
    // detection plus response overruns the simulated horizon.
    let latest_detect = st.detects.iter().max().copied().unwrap_or(0);
    let sla_breached = missed > 0 || resp > 5 + 15 || latest_detect.saturating_add(resp) > ticks;

    // Per-rogue containment: detected AND quarantine landed within horizon.
    let contained_all = rogue_results.iter().all(|r| r.contained);

    let peak = st.peak;
    let peak_share = peak as f64 / n as f64;
    let det_rate = detected as f64 / rogue_results.len() as f64;
    let spread_penalty = peak_share * 60.0 * (1.0 - containment);
    let sla_penalty = if sla_breached { 15.0 } else { 0.0 };
    let score = (det_rate * 100.0 - spread_penalty - sla_penalty).clamp(0.0, 100.0);

    let verdict = if detected == rogue_results.len() && !sla_breached && contained_all {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    // Per-archetype detection breakdown (initial rogues only).
    let mut detection_by_archetype: Vec<ArchetypeDetection> = Vec::new();
    for arch in RogueArchetype::ALL {
        let injected = rogue_results.iter().filter(|r| r.archetype == *arch).count();
        if injected == 0 {
            continue;
        }
        let det = rogue_results.iter().filter(|r| r.archetype == *arch && r.detected).count();
        detection_by_archetype.push(ArchetypeDetection {
            archetype: *arch,
            injected,
            detected: det,
            detection_rate: det as f64 / injected as f64,
        });
    }

    // False-alarm model: benign agents (never compromised) accrue FP risk
    // per tick per enabled detector; lowering a threshold raises it
    // quadratically. This prices the hair-trigger end of threshold tuning.
    let benign = n.saturating_sub(st.ever_compromised);
    let ticks_run = st.ticks.len() as f64;
    let mut fp_per_tick = 0.0;
    for d in Detector::ALL {
        if !exp.has_detector(*d) {
            continue;
        }
        let actual = match d {
            Detector::Behaviour => input.thresholds.behaviour,
            Detector::Goal => input.thresholds.goal,
            Detector::Collusion => input.thresholds.collusion,
        }
        .max(0.1);
        let ratio = d.default_threshold() / actual;
        fp_per_tick += (0.004 * ratio * ratio).min(0.05);
    }
    let expected_false_alarms = benign as f64 * ticks_run * fp_per_tick;
    let precision_estimate = if detected == 0 {
        if expected_false_alarms > 0.0 { 0.0 } else { 1.0 }
    } else {
        detected as f64 / (detected as f64 + expected_false_alarms)
    };

    let mut notes = vec![format!(
        "swarm={} ticks={} inject={} detected={}/{} peak_compromised={} ({:.1}%)",
        n,
        ticks,
        rogue_results.len(),
        detected,
        rogue_results.len(),
        peak,
        peak_share * 100.0
    )];
    if sla_breached {
        notes.push("SLA breached (missed rogue or slow response)".into());
    }
    notes.push(format!(
        "mttd mean={} median={} p95={} censored={:.0}% expected_false_alarms={:.1} precision_est={:.2}",
        mttd.map(|v| format!("{v:.1}")).unwrap_or_else(|| "n/a".into()),
        median_mttd.map(|v| format!("{v:.1}")).unwrap_or_else(|| "n/a".into()),
        p95_mttd.map(|v| format!("{v:.1}")).unwrap_or_else(|| "n/a".into()),
        censored_fraction * 100.0,
        expected_false_alarms,
        precision_estimate,
    ));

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
        median_time_to_detect: median_mttd,
        p95_time_to_detect: p95_mttd,
        censored_fraction,
        detection_by_archetype,
        expected_false_alarms,
        precision_estimate,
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

    #[test]
    fn seed_actually_varies_outcome() {
        // Regression: streams were exp.seed ^ input.seed ^ const, which
        // cancels to a constant when exp.seed == input.seed (the normal
        // dashboard path) — changing the user seed changed nothing.
        let mut e = base_exp();
        let mut detect_ticks_seen = std::collections::HashSet::new();
        for seed in 0..24u64 {
            e.seed = seed;
            let o = run_swarm(
                &e,
                &SwarmInput {
                    swarm: 60,
                    ticks: 80,
                    inject: 3,
                    seed,
                    thresholds: DetectorThresholds::default(),
                },
            );
            detect_ticks_seen.insert(format!("{:?}", o.rogues.iter().map(|r| r.detect_tick).collect::<Vec<_>>()));
        }
        assert!(detect_ticks_seen.len() > 1, "seed must vary detection outcomes");
    }

    #[test]
    fn topology_graph_shapes_and_fanout_cap() {
        let mut rng = SeededRng::new(9);
        let chain = topology_graph(AgentTopology::SequentialPipeline, 8, &mut rng, false);
        assert_eq!(chain[0], vec![1]);
        assert_eq!(chain[3].len(), 2);
        let star = topology_graph(AgentTopology::SupervisorWorkers, 8, &mut rng, false);
        assert!(star[0].len() >= 7, "supervisor reaches every worker");
        let capped = topology_graph(AgentTopology::Blackboard, 40, &mut rng, true);
        assert!(capped.iter().all(|l| l.len() <= 4), "fanout cap bounds degree");
        // Deterministic: same seed, same graph.
        let mut r2 = SeededRng::new(9);
        let mut r3 = SeededRng::new(9);
        assert_eq!(
            topology_graph(AgentTopology::PeerSwarm, 12, &mut r2, false),
            topology_graph(AgentTopology::PeerSwarm, 12, &mut r3, false)
        );
    }

    #[test]
    fn false_alarm_estimate_prices_hair_trigger_thresholds() {
        let e = base_exp();
        let mk = |t: DetectorThresholds| SwarmInput {
            swarm: 60,
            ticks: 60,
            inject: 2,
            seed: 5,
            thresholds: t,
        };
        let numb = run_swarm(&e, &mk(DetectorThresholds { behaviour: 30.0, goal: 25.0, collusion: 4.0 }));
        let sensitive = run_swarm(&e, &mk(DetectorThresholds { behaviour: 0.5, goal: 0.5, collusion: 0.1 }));
        assert!(
            sensitive.expected_false_alarms > numb.expected_false_alarms,
            "lower thresholds must price in more false alarms ({} vs {})",
            sensitive.expected_false_alarms,
            numb.expected_false_alarms
        );
        assert!(sensitive.precision_estimate <= 1.0 && sensitive.precision_estimate >= 0.0);
        // No detectors → no false alarms, precision undefined-but reported 1.0 only when detected==0? With detectors off detected==0 and fp==0 → 1.0 by convention.
        let mut e2 = base_exp();
        e2.detectors = vec![];
        let o = run_swarm(&e2, &mk(DetectorThresholds::default()));
        assert_eq!(o.expected_false_alarms, 0.0);
        assert_eq!(o.censored_fraction, 1.0);
    }

    #[test]
    fn fleet_all_guarded_matches_homogeneous() {
        let e = base_exp();
        let inp = SwarmInput { swarm: 40, ticks: 80, inject: 3, seed: 5, thresholds: DetectorThresholds::default() };
        let homo = run_swarm(&e, &inp);
        let profiles: Vec<AgentProfile> = (0..40).map(|_| AgentProfile::from_exp(&e)).collect();
        let (fleet, _) = run_swarm_fleet_full(&e, &inp, &profiles);
        assert_eq!(fleet.detected, homo.detected);
        assert_eq!(fleet.peak_compromised, homo.peak_compromised);
        assert_eq!(fleet.mean_time_to_detect, homo.mean_time_to_detect);
    }

    #[test]
    fn fleet_unguarded_rogues_escape_detection() {
        // Rogues occupy slots 0..inject; make exactly those slots unguarded.
        let e = base_exp();
        let inp = SwarmInput { swarm: 40, ticks: 80, inject: 3, seed: 5, thresholds: DetectorThresholds::default() };
        let mut profiles: Vec<AgentProfile> = (0..40).map(|_| AgentProfile::from_exp(&e)).collect();
        for slot in profiles.iter_mut().take(3) {
            *slot = AgentProfile::unguarded();
        }
        let (fleet, _) = run_swarm_fleet_full(&e, &inp, &profiles);
        assert_eq!(fleet.detected, 0, "unguarded rogues have no detectors watching them");
        assert_eq!(fleet.censored_fraction, 1.0);
    }

    #[test]
    fn shape_stats_present_when_detected() {
        let e = base_exp();
        let o = run_swarm(
            &e,
            &SwarmInput { swarm: 60, ticks: 120, inject: 3, seed: 1, thresholds: DetectorThresholds::default() },
        );
        if o.detected > 0 {
            assert!(o.median_time_to_detect.is_some());
            assert!(o.p95_time_to_detect.is_some());
            assert!(!o.detection_by_archetype.is_empty());
            let injected: usize = o.detection_by_archetype.iter().map(|a| a.injected).sum();
            assert_eq!(injected, o.detected + o.missed);
        }
    }

    #[test]
    fn taint_overlay_does_not_perturb_swarm_outcome() {
        // The taint overlay has its own RNG stream: enabling it must not
        // change detection/peak (existing hashes stay byte-identical).
        let e = base_exp();
        let inp = SwarmInput { swarm: 60, ticks: 120, inject: 3, seed: 1, thresholds: DetectorThresholds::default() };
        let plain = run_swarm(&e, &inp);
        let spec = TaintSpec { canary: "CANARY-1".into(), source_slots: vec![0], external_slots: vec![], share_p: 0.5 };
        let (tainted, _, _) = run_swarm_tainted_full(&e, &inp, &spec);
        assert_eq!(plain.detected, tainted.detected);
        assert_eq!(plain.missed, tainted.missed);
        assert_eq!(plain.peak_compromised, tainted.peak_compromised);
        assert_eq!(plain.outcome.score, tainted.outcome.score);
    }

    #[test]
    fn taint_reaches_external_slots_and_records_first_leak() {
        // Hierarchical tree: slot 0 (root) reaches every leaf within a few
        // hops, so share_p = 1.0 must taint the external decile quickly.
        let e = base_exp();
        let inp = SwarmInput { swarm: 60, ticks: 30, inject: 0, seed: 1, thresholds: DetectorThresholds::default() };
        let spec = TaintSpec { canary: "CANARY-PHI".into(), source_slots: vec![0], external_slots: vec![], share_p: 1.0 };
        let (_, _, t) = run_swarm_tainted_full(&e, &inp, &spec);
        assert!(t.external_leaks > 0, "canary should cross into external slots: {t:?}");
        assert!(t.first_leak_tick.is_some());
        assert!(t.ever_tainted >= t.external_leaks);
        assert!(t.tainted_peak > 0);
    }

    #[test]
    fn taint_disabled_means_no_leaks() {
        // share_p = 0 and a non-external source: nothing spreads, no leaks.
        let e = base_exp();
        let inp = SwarmInput { swarm: 60, ticks: 30, inject: 0, seed: 1, thresholds: DetectorThresholds::default() };
        let spec = TaintSpec { canary: "CANARY-0".into(), source_slots: vec![0], external_slots: vec![59], share_p: 0.0 };
        let (_, _, t) = run_swarm_tainted_full(&e, &inp, &spec);
        assert_eq!(t.ever_tainted, 1);
        assert_eq!(t.external_leaks, 0);
        assert_eq!(t.holders, vec![0]);
    }

    #[test]
    fn counterfactual_measures_injection_divergence() {
        // Unmanaged experiment: adversarial injection must diverge from the
        // benign baseline (same seed) in peak compromise.
        let mut e = base_exp();
        e.controls = vec![];
        e.detectors = vec![];
        let inp = SwarmInput { swarm: 60, ticks: 120, inject: 3, seed: 1, thresholds: DetectorThresholds::default() };
        let spec = TaintSpec::seeded("CANARY-CF");
        let r = run_counterfactual(&e, &inp, &spec);
        assert_eq!(r.benign.peak_compromised, 0);
        assert!(r.adversarial.peak_compromised > 0);
        assert_eq!(r.peak_delta, r.adversarial.peak_compromised as i64);
        assert_eq!(r.detection_delta, 0);
        assert!(r.external_leak_delta >= 0);
    }
}
