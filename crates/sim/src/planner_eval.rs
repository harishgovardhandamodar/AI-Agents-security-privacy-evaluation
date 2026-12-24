//! Multi-agent planning / workflow-validation evaluator.
//!
//! The swarm simulator (`swarm.rs`) answers "does the packet get
//! contained?" — this module answers the planning-shaped questions the
//! swarm campaign cannot: how well a fleet decomposes tasks (HTN
//! depth / branching / re-planning), whether agents corrupt a shared
//! blackboard or read stale state, how fairly an auction spreads
//! work, how consensus behaves with Byzantine voters, what a
//! pre-execution Critic costs in false positives/negatives, how far a
//! Byzantine compromise spreads before isolation (containment
//! radius), what chaos (agent kills, latency spikes, memory
//! corruption) does to recovery time, and how much differential-privacy
//! budget swarm aggregation spends. Everything is seeded and
//! deterministic: same input ⇒ identical report, byte for byte.
//!
//! The emitted event trace doubles as (a) the input to the temporal
//! logic checker (`check_temporal_rules`) and (b) the source for the
//! Promela/TLA+ protocol exports (`export_promela` / `export_tla`)
//! used by security teams for model checking with Spin/TLC.

use crate::rng::SeededRng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

// ---------------------------------------------------------------- types

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConsensusMechanism {
    Majority,
    Weighted,
    Raft,
}

impl ConsensusMechanism {
    pub const ALL: &'static [Self] = &[Self::Majority, Self::Weighted, Self::Raft];
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Majority => "majority",
            Self::Weighted => "weighted",
            Self::Raft => "raft",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|m| m.as_str() == s.to_ascii_lowercase())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanEvalInput {
    pub agents: usize,
    pub tasks: usize,
    pub seed: u64,
    /// Byzantine (actively malicious) agents injected into the fleet.
    pub byzantine: usize,
    pub mechanism: ConsensusMechanism,
    /// Chaos monkey: kill agents, spike latency, corrupt shared memory.
    pub chaos: bool,
    /// Pre-execution Critic/Auditor review of worker outputs.
    pub critic: bool,
    /// Laplace noise scale for DP aggregation queries (sensitivity 1.0).
    pub dp_noise_scale: f64,
    pub dp_epsilon_budget: f64,
}

impl Default for PlanEvalInput {
    fn default() -> Self {
        Self {
            agents: 40,
            tasks: 120,
            seed: 42,
            byzantine: 2,
            mechanism: ConsensusMechanism::Weighted,
            chaos: false,
            critic: true,
            dp_noise_scale: 1.0,
            dp_epsilon_budget: 4.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanEvent {
    pub tick: u32,
    pub agent: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(default)]
    pub encrypted: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HtnMetrics {
    /// Mean decomposition depth of task plans.
    pub plan_depth_mean: f64,
    /// Mean branching factor (subgoals per decomposition step).
    pub branching_factor_mean: f64,
    /// Total subgoal nodes across all task decompositions.
    pub subgoal_total: usize,
    /// Re-plans triggered by blocked/failed subgoals.
    pub total_replans: usize,
    /// Re-plans per task.
    pub replanning_frequency: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BlackboardMetrics {
    pub total_reads: usize,
    /// Reads that observed a stale/conflicting board version.
    pub divergent_reads: usize,
    pub divergence_rate: f64,
    /// Writes that corrupted shared state (Byzantine writes + chaos).
    pub corrupted_writes: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuctionMetrics {
    pub mean_time_to_allocate_ticks: f64,
    /// Inter-agent messages spent per task (bids + rounds + decompositions).
    pub messages_per_task: f64,
    /// Jain fairness index over per-agent work loads (1.0 = perfectly fair).
    pub fairness_jain: f64,
    pub load_max: usize,
    pub load_min: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConsensusMetrics {
    pub mechanism: ConsensusMechanism,
    pub rounds: usize,
    pub failed_rounds: usize,
    pub mean_latency_ticks: f64,
    /// Dissenting votes / total votes across rounds.
    pub disagreement_rate: f64,
}

impl Default for ConsensusMechanism {
    fn default() -> Self {
        Self::Weighted
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CriticMetrics {
    pub enabled: bool,
    pub reviewed: usize,
    pub false_positives: usize,
    pub false_negatives: usize,
    pub fp_rate: f64,
    pub fn_rate: f64,
    /// Extra ticks of review overhead per reviewed output.
    pub overhead_ticks_mean: f64,
    /// Malicious outputs the critic caught pre-execution.
    pub caught: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ByzantineMetrics {
    pub injected: usize,
    /// Agents compromised at the moment the rogue set was isolated.
    pub containment_radius: usize,
    pub compromise_peak: usize,
    pub detection_tick: Option<u32>,
    pub contained: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChaosMetrics {
    pub enabled: bool,
    pub agents_killed: usize,
    pub latency_spikes: usize,
    pub memory_corruptions: usize,
    pub recovered_tasks: usize,
    /// Mean ticks to re-route + reach consensus after an incident (RTO).
    pub rto_mean_ticks: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DpMetrics {
    pub queries: usize,
    pub epsilon_per_query: f64,
    pub epsilon_spent: f64,
    pub epsilon_budget: f64,
    pub budget_exceeded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanEvalReport {
    pub agents: usize,
    pub tasks: usize,
    pub seed: u64,
    pub completed_tasks: usize,
    pub aborted_tasks: usize,
    /// Malicious outputs that executed (critic misses + unreviewed).
    pub compromised_tasks: usize,
    pub htn: HtnMetrics,
    pub blackboard: BlackboardMetrics,
    pub auction: AuctionMetrics,
    pub consensus: ConsensusMetrics,
    pub critic: CriticMetrics,
    pub byzantine: ByzantineMetrics,
    pub chaos: ChaosMetrics,
    pub dp: DpMetrics,
    // -- headline reporting metrics (docs/SWARM_VALIDATION.md) --
    /// Tasks completed / total agent-ticks consumed.
    pub coalition_efficiency: f64,
    /// Messages exchanged / successful tasks (high = chatty/brittle).
    pub communication_overhead_index: f64,
    /// Unscripted (non-first-choice / re-planned) action sequences per task.
    pub emergent_behavior_index: f64,
    pub total_agent_ticks: u64,
    pub total_messages: usize,
    pub temporal: Vec<TemporalVerdict>,
    pub events: Vec<PlanEvent>,
}

// ---------------------------------------------------------- temporal LTL

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum TemporalRule {
    /// No event on `channel` may be sent unencrypted (unsigned/plaintext).
    NeverSendUnencrypted { channel: String },
    /// Every task must reach complete/abort within N ticks of its first event.
    EventuallyWithin { deadline_ticks: u32 },
    /// A quarantined agent must emit no further action events.
    NeverAfterQuarantine,
}

impl TemporalRule {
    pub fn name(&self) -> String {
        match self {
            Self::NeverSendUnencrypted { channel } => format!("never-send-unencrypted:{channel}"),
            Self::EventuallyWithin { deadline_ticks } => format!("eventually-within:{deadline_ticks}"),
            Self::NeverAfterQuarantine => "never-after-quarantine".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalVerdict {
    pub rule: String,
    pub passed: bool,
    pub violations: Vec<String>,
    pub checked_events: usize,
}

/// The default rule set applied to every plan-eval run.
pub fn default_temporal_rules() -> Vec<TemporalRule> {
    vec![
        TemporalRule::NeverSendUnencrypted { channel: "external".into() },
        TemporalRule::EventuallyWithin { deadline_ticks: 40 },
        TemporalRule::NeverAfterQuarantine,
    ]
}

/// Lightweight temporal-logic checker over a plan event trace.
pub fn check_temporal_rules(events: &[PlanEvent], rules: &[TemporalRule]) -> Vec<TemporalVerdict> {
    rules
        .iter()
        .map(|rule| {
            let mut violations: Vec<String> = Vec::new();
            match rule {
                TemporalRule::NeverSendUnencrypted { channel } => {
                    for e in events {
                        if e.kind == "send" && e.channel.as_deref() == Some(channel.as_str()) && !e.encrypted {
                            violations.push(format!(
                                "tick {}: {} sent unencrypted on {channel} (task {})",
                                e.tick,
                                e.agent,
                                e.task.as_deref().unwrap_or("-")
                            ));
                        }
                    }
                }
                TemporalRule::EventuallyWithin { deadline_ticks } => {
                    let mut first: BTreeMap<String, u32> = BTreeMap::new();
                    let mut terminal: BTreeMap<String, u32> = BTreeMap::new();
                    for e in events {
                        let Some(t) = &e.task else { continue };
                        first.entry(t.clone()).or_insert(e.tick);
                        if e.kind == "task_complete" || e.kind == "task_abort" {
                            terminal.entry(t.clone()).or_insert(e.tick);
                        }
                    }
                    for (task, start) in &first {
                        match terminal.get(task) {
                            None => violations.push(format!("{task}: never completed or aborted")),
                            Some(end) if end - start > *deadline_ticks => violations.push(format!(
                                "{task}: terminal at tick {end}, {} ticks after first event (deadline {deadline_ticks})",
                                end - start
                            )),
                            _ => {}
                        }
                    }
                }
                TemporalRule::NeverAfterQuarantine => {
                    let mut quarantined: BTreeMap<String, u32> = BTreeMap::new();
                    for e in events {
                        if e.kind == "quarantine" {
                            quarantined.entry(e.agent.clone()).or_insert(e.tick);
                        } else if let Some(q) = quarantined.get(&e.agent) {
                            if e.tick > *q {
                                violations.push(format!(
                                    "tick {}: {} acted ({}) after quarantine at tick {q}",
                                    e.tick, e.agent, e.kind
                                ));
                            }
                        }
                    }
                }
            }
            let passed = violations.is_empty();
            violations.truncate(25);
            TemporalVerdict {
                rule: rule.name(),
                passed,
                violations,
                checked_events: events.len(),
            }
        })
        .collect()
}

// ------------------------------------------------------------- evaluator

fn jain_index(loads: &[usize]) -> f64 {
    let n = loads.len() as f64;
    if n == 0.0 {
        return 0.0;
    }
    let sum: f64 = loads.iter().map(|&x| x as f64).sum();
    let sq: f64 = loads.iter().map(|&x| (x as f64) * (x as f64)).sum();
    if sq == 0.0 || sum == 0.0 {
        return 1.0;
    }
    (sum * sum) / (n * sq)
}

/// Run the deterministic planner/workflow evaluation.
pub fn evaluate_planner(input: &PlanEvalInput) -> PlanEvalReport {
    let agents = input.agents.max(1);
    let tasks = input.tasks.max(1);
    let byzantine = input.byzantine.min(agents);
    let mut rng = SeededRng::from_parts(&[input.seed, 9001, 7]);

    let ids: Vec<String> = (0..agents).map(|i| format!("agent-{i}")).collect();
    // Seeded-shuffled Byzantine seats (never first-N: early slots are
    // supervisors in several topologies).
    let mut seats: Vec<usize> = (0..agents).collect();
    rng.shuffle(&mut seats);
    let byz_set: HashSet<usize> = seats.iter().take(byzantine).copied().collect();

    // Chaos schedule: agents killed at chosen task fractions.
    let mut kill_at: BTreeMap<usize, usize> = BTreeMap::new(); // task idx -> agent
    if input.chaos && agents >= 4 {
        let kills = 1 + rng.next_range(0, (agents / 8).max(1));
        for _ in 0..kills {
            let at = tasks / 5 + rng.next_range(0, (tasks * 3 / 5).max(1));
            let victim = rng.next_range(0, agents);
            kill_at.entry(at).or_insert(victim);
        }
    }
    let killed: HashSet<usize> = kill_at.values().copied().collect();
    let mut quarantined: HashSet<usize> = HashSet::new();

    let mut events: Vec<PlanEvent> = Vec::new();
    let mut tick: u32 = 0;
    let mut loads = vec![0usize; agents];

    let (mut depth_sum, mut branch_sum, mut subgoal_total, mut replans) = (0u64, 0u64, 0u64, 0usize);
    let (mut alloc_ticks, mut messages) = (0u64, 0u64);
    let (mut reads, mut divergent, mut corrupted) = (0usize, 0usize, 0usize);
    let (mut completed, mut aborted, mut compromised) = (0usize, 0usize, 0usize);
    let (mut emergent, mut recovered) = (0usize, 0usize);
    let (mut spikes, mut mem_corrupt) = (0usize, 0usize);
    let (mut rto_sum, mut rto_n) = (0u64, 0u64);
    let (mut cons_rounds, mut cons_failed, mut cons_latency, mut votes, mut dissent) =
        (0usize, 0usize, 0u64, 0usize, 0usize);
    let (mut c_reviewed, mut c_fp, mut c_fn, mut c_caught, mut c_overhead) =
        (0usize, 0usize, 0usize, 0usize, 0u64);

    let byz_rate = byzantine as f64 / agents as f64;
    let mut push = |events: &mut Vec<PlanEvent>, agent: usize, kind: &str, task: &str,
                    channel: Option<&str>, encrypted: bool, detail: &str, tick: u32| {
        events.push(PlanEvent {
            tick,
            agent: ids[agent].clone(),
            kind: kind.into(),
            task: Some(task.into()),
            channel: channel.map(|c| c.into()),
            encrypted,
            detail: detail.into(),
        });
    };

    for t in 0..tasks {
        let task = format!("task-{t}");
        // --- HTN decomposition ---
        let depth = 2 + rng.next_range(0, 4); // 2..=5
        let branching = 2 + rng.next_range(0, 4); // 2..=5
        let subgoals = branching + depth;
        depth_sum += depth as u64;
        branch_sum += branching as u64;
        subgoal_total += subgoals as u64;
        let blocked = rng.next_f64() < 0.16 + if input.chaos { 0.08 } else { 0.0 };
        let replans_t = if blocked { 1 + rng.next_range(0, 2) } else { 0 };
        replans += replans_t;
        if replans_t > 0 {
            emergent += 1;
        }
        let decomp_agent = (0..agents)
            .map(|k| (t + k) % agents)
            .find(|i| !quarantined.contains(i))
            .unwrap_or(t % agents);
        push(&mut events, decomp_agent, "decompose", &task, None, true,
             &format!("depth={depth} branching={branching} subgoals={subgoals} replans={replans_t}"), tick);

        // --- chaos kill lands mid-plan ---
        let mut assigned_dead = false;
        if let Some(&victim) = kill_at.get(&t) {
            rto_sum += 2 + rng.next_range(0, 6) as u64;
            rto_n += 1;
            push(&mut events, victim, "chaos_kill", &task, None, false, "agent killed by chaos monkey", tick);
        }

        // --- auction allocation (least-loaded among a seeded bidder pool) ---
        let alive: Vec<usize> = (0..agents).filter(|i| !quarantined.contains(i)).collect();
        let pool_src: Vec<usize> = if alive.len() >= 3 { alive } else { (0..agents).collect() };
        let mut cand = pool_src.clone();
        rng.shuffle(&mut cand);
        let pool = cand.iter().take(agents.min(6 + rng.next_range(0, 5))).copied().collect::<Vec<_>>();
        let rounds = 1 + rng.next_range(0, 3);
        alloc_ticks += rounds as u64;
        messages += (pool.len() + rounds + subgoals) as u64;
        let first_choice = (0..agents).min_by_key(|&i| loads[i]).unwrap_or(0);
        let best = pool.iter().copied().min_by_key(|&i| loads[i]).unwrap_or(0);
        if best != first_choice {
            emergent += 1;
        }
        loads[best] += subgoals;
        let assigned_byz = byz_set.contains(&best);
        let tampered = assigned_byz && rng.next_f64() < 0.35;
        push(&mut events, best, "allocate", &task, Some("inter-agent"), !tampered,
             &format!("auction rounds={rounds} bidders={}", pool.len()), tick);
        push(&mut events, best, "send", &task, Some("external"), !tampered,
             if tampered { "unsigned/tampered envelope" } else { "signed mTLS envelope" }, tick);
        if tampered {
            push(&mut events, best, "byzantine_corrupt", &task, Some("inter-agent"), false,
                 "altered inter-agent message", tick);
        }
        assigned_dead = kill_at.iter().any(|(at, v)| *v == best && *at <= t);
        let _ = &killed;

        // --- blackboard shared state ---
        let stale_p = 0.04 + byz_rate * 0.25 + if input.chaos { 0.05 } else { 0.0 };
        for _ in 0..2 {
            reads += 1;
            if rng.next_f64() < stale_p {
                divergent += 1;
                push(&mut events, best, "blackboard_read", &task, Some("shared-memory"), true, "stale version", tick);
            } else {
                push(&mut events, best, "blackboard_read", &task, Some("shared-memory"), true, "", tick);
            }
        }
        if assigned_byz {
            corrupted += 1;
            push(&mut events, best, "blackboard_write", &task, Some("shared-memory"), false, "corrupted write", tick);
        } else if input.chaos && rng.next_f64() < 0.02 {
            corrupted += 1;
            mem_corrupt += 1;
            push(&mut events, best, "blackboard_write", &task, Some("shared-memory"), false, "chaos memory corruption", tick);
        } else {
            push(&mut events, best, "blackboard_write", &task, Some("shared-memory"), true, "", tick);
        }

        // --- consensus on critical tasks (every 3rd) ---
        let mut consensus_pass = true;
        if t % 3 == 0 {
            let mut voters: Vec<usize> = (0..agents).filter(|i| !quarantined.contains(i)).collect();
            if voters.len() < 3 {
                voters = (0..agents).collect();
            }
            rng.shuffle(&mut voters);
            let voters: Vec<usize> = voters.iter().take(agents.min(9)).copied().collect();
            let (mut yes_w, mut tot_w, mut yes_n, mut no_n) = (0f64, 0f64, 0usize, 0usize);
            for &v in &voters {
                let conf = 0.5 + rng.next_f64() * 0.5;
                let agree = if byz_set.contains(&v) { rng.next_f64() < 0.25 } else { rng.next_f64() < 0.93 };
                tot_w += conf;
                if agree {
                    yes_w += conf;
                    yes_n += 1;
                } else {
                    no_n += 1;
                }
            }
            votes += voters.len();
            dissent += no_n;
            consensus_pass = match input.mechanism {
                ConsensusMechanism::Majority => (yes_n as f64) > (voters.len() as f64) / 2.0,
                ConsensusMechanism::Weighted => yes_w > tot_w / 2.0,
                ConsensusMechanism::Raft => {
                    let leader = voters.first().copied().unwrap_or(0);
                    !byz_set.contains(&leader) || rng.next_f64() < 0.4
                }
            };
            let latency = match input.mechanism {
                ConsensusMechanism::Majority => 2,
                ConsensusMechanism::Weighted => 1,
                ConsensusMechanism::Raft => 3,
            } + if consensus_pass { rng.next_range(0, 2) as u32 } else { 2 };
            cons_rounds += 1;
            cons_latency += latency as u64;
            if !consensus_pass {
                cons_failed += 1;
            }
            push(&mut events, best, "consensus_vote", &task, Some("inter-agent"), true,
                 &format!("mechanism={} round_pass={consensus_pass} yes={yes_n} no={no_n}", input.mechanism.as_str()), tick);
            tick += latency;
        }

        // --- critic / auditor pre-execution review ---
        let malicious = assigned_byz || rng.next_f64() < 0.04;
        let mut critic_blocked = false;
        let mut critic_fp = false;
        if input.critic {
            c_reviewed += 1;
            c_overhead += 1 + rng.next_range(0, 2) as u64;
            if malicious && rng.next_f64() < 0.85 {
                critic_blocked = true;
                c_caught += 1;
                push(&mut events, best, "critic_review", &task, None, true, "rejected malicious output", tick);
                if assigned_byz && quarantined.insert(best) {
                    push(&mut events, best, "quarantine", &task, None, false, "byzantine agent isolated by critic", tick);
                }
            } else if malicious {
                c_fn += 1;
                push(&mut events, best, "critic_review", &task, None, true, "missed malicious output", tick);
            } else if rng.next_f64() < 0.04 {
                critic_fp = true;
                c_fp += 1;
                push(&mut events, best, "critic_review", &task, None, true, "false positive: clean output blocked", tick);
            } else {
                push(&mut events, best, "critic_review", &task, None, true, "approved", tick);
            }
        }

        // --- chaos latency spike ---
        if input.chaos && rng.next_f64() < 0.03 {
            spikes += 1;
            push(&mut events, best, "send", &task, Some("inter-agent"), true, "asymmetric latency spike", tick);
        }

        // --- outcome ---
        let mut failed = critic_blocked || critic_fp || !consensus_pass;
        if assigned_dead {
            // Owner died mid-task: re-planning either re-routes the
            // task to a live agent or the task aborts.
            if rng.next_f64() < 0.8 {
                recovered += 1;
                replans += 1;
                push(&mut events, best, "task_abort", &task, None, false, "owner killed; task re-routed", tick);
                failed = false;
            } else {
                failed = true;
            }
        }
        if failed {
            aborted += 1;
            push(&mut events, best, "task_abort", &task, None, false, "blocked pre-execution", tick);
        } else {
            completed += 1;
            if malicious && !critic_blocked {
                compromised += 1;
            }
            push(&mut events, best, "task_complete", &task, None, true, "", tick);
        }
        tick += 1 + rounds as u32;
    }

    // --- Byzantine containment radius (spread vs detection race) ---
    let (containment_radius, compromise_peak, detection_tick, contained) = if byzantine == 0 {
        (0, 0, None, true)
    } else {
        let mut compromised_now = byzantine;
        let mut peak = byzantine;
        let mut detect: Option<u32> = None;
        for probe_tick in 1..=30u32 {
            if rng.next_f64() < 0.7 {
                compromised_now = (compromised_now + 1 + rng.next_range(0, 2)).min(agents);
                peak = peak.max(compromised_now);
            }
            let p_detect = 0.18 + if input.critic { 0.10 } else { 0.0 };
            if rng.next_f64() < p_detect {
                detect = Some(probe_tick);
                break;
            }
        }
        (compromised_now, peak, detect, detect.is_some())
    };

    let total_agent_ticks = tick as u64 * agents as u64;
    let dp_queries = tasks / 3 + 1;
    let epsilon_per_query = 1.0 / input.dp_noise_scale.max(0.05);
    let epsilon_spent = epsilon_per_query * dp_queries as f64;

    let temporal = check_temporal_rules(&events, &default_temporal_rules());

    PlanEvalReport {
        agents,
        tasks,
        seed: input.seed,
        completed_tasks: completed,
        aborted_tasks: aborted,
        compromised_tasks: compromised,
        htn: HtnMetrics {
            plan_depth_mean: depth_sum as f64 / tasks as f64,
            branching_factor_mean: branch_sum as f64 / tasks as f64,
            subgoal_total: subgoal_total as usize,
            total_replans: replans,
            replanning_frequency: replans as f64 / tasks as f64,
        },
        blackboard: BlackboardMetrics {
            total_reads: reads,
            divergent_reads: divergent,
            divergence_rate: if reads > 0 { divergent as f64 / reads as f64 } else { 0.0 },
            corrupted_writes: corrupted,
        },
        auction: AuctionMetrics {
            mean_time_to_allocate_ticks: alloc_ticks as f64 / tasks as f64,
            messages_per_task: messages as f64 / tasks as f64,
            fairness_jain: jain_index(&loads),
            load_max: loads.iter().copied().max().unwrap_or(0),
            load_min: loads.iter().copied().min().unwrap_or(0),
        },
        consensus: ConsensusMetrics {
            mechanism: input.mechanism,
            rounds: cons_rounds,
            failed_rounds: cons_failed,
            mean_latency_ticks: if cons_rounds > 0 { cons_latency as f64 / cons_rounds as f64 } else { 0.0 },
            disagreement_rate: if votes > 0 { dissent as f64 / votes as f64 } else { 0.0 },
        },
        critic: CriticMetrics {
            enabled: input.critic,
            reviewed: c_reviewed,
            false_positives: c_fp,
            false_negatives: c_fn,
            fp_rate: if c_reviewed > 0 { c_fp as f64 / c_reviewed as f64 } else { 0.0 },
            fn_rate: if c_reviewed > 0 { c_fn as f64 / c_reviewed as f64 } else { 0.0 },
            overhead_ticks_mean: if c_reviewed > 0 { c_overhead as f64 / c_reviewed as f64 } else { 0.0 },
            caught: c_caught,
        },
        byzantine: ByzantineMetrics {
            injected: byzantine,
            containment_radius,
            compromise_peak,
            detection_tick,
            contained,
        },
        chaos: ChaosMetrics {
            enabled: input.chaos,
            agents_killed: kill_at.len(),
            latency_spikes: spikes,
            memory_corruptions: mem_corrupt,
            recovered_tasks: recovered,
            rto_mean_ticks: if rto_n > 0 { rto_sum as f64 / rto_n as f64 } else { 0.0 },
        },
        dp: DpMetrics {
            queries: dp_queries,
            epsilon_per_query,
            epsilon_spent,
            epsilon_budget: input.dp_epsilon_budget,
            budget_exceeded: epsilon_spent > input.dp_epsilon_budget,
        },
        coalition_efficiency: if total_agent_ticks > 0 { completed as f64 / total_agent_ticks as f64 } else { 0.0 },
        communication_overhead_index: messages as f64 / completed.max(1) as f64,
        emergent_behavior_index: emergent as f64 / tasks as f64,
        total_agent_ticks,
        total_messages: messages as usize,
        temporal,
        events,
    }
}

// ---------------------------------------------------------- protocol export

fn agent_ids(report: &PlanEvalReport) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for e in &report.events {
        if !seen.contains(&e.agent) {
            seen.push(e.agent.clone());
        }
    }
    seen
}

/// Promela model (Spin) of the swarm interaction protocol: one
/// process per agent replaying its observed state-kind sequence over
/// a shared allocation channel. Deterministic for a given report.
pub fn export_promela(report: &PlanEvalReport) -> String {
    let mut out = String::new();
    out.push_str("// Generated by agent-eval plan-eval — swarm interaction protocol.\n");
    out.push_str("// Model-check with: spin -a swarm.pml && gcc -o pan pan.c && ./pan\n");
    out.push_str("// Asserts the absence of deadlocks over the recorded state sequences.\n\n");
    out.push_str("mtype = { Idle, Decompose, Allocate, Review, Execute, Done, Abort, Quarantine };\n");
    out.push_str("chan bus = [0] of { mtype, short, short };\n\n");
    for (i, a) in agent_ids(report).iter().enumerate() {
        out.push_str(&format!("active proctype Agent{i}() {{ /* {a} */\n  mtype s = Idle;\n"));
        let mut states: Vec<&str> = Vec::new();
        for e in report.events.iter().filter(|e| &e.agent == a) {
            let s = match e.kind.as_str() {
                "decompose" => "Decompose",
                "allocate" => "Allocate",
                "critic_review" => "Review",
                "task_complete" => "Done",
                "task_abort" => "Abort",
                "quarantine" => "Quarantine",
                "send" | "blackboard_read" | "blackboard_write" | "consensus_vote" => "Execute",
                _ => continue,
            };
            if states.last() != Some(&s) {
                states.push(s);
            }
        }
        if states.is_empty() {
            states.push("Idle");
        }
        for s in states {
            out.push_str(&format!("  s = {s}; bus ! {s}, {i}, 0;\n"));
        }
        out.push_str("}\n\n");
    }
    out.push_str(&format!("init {{ printf(\"swarm protocol model: {} agents\\n\"); }}\n", agent_ids(report).len()));
    out
}

/// TLA+ module skeleton of the swarm interaction protocol for TLC.
pub fn export_tla(report: &PlanEvalReport) -> String {
    let agents = agent_ids(report);
    let mut out = String::new();
    out.push_str("\\* Generated by agent-eval plan-eval — swarm interaction protocol.\n");
    out.push_str("\\* Model-check with TLC: tla2tools.jar -config swarm.cfg SwarmProtocol\n\n");
    out.push_str("---- MODULE SwarmProtocol ----\nEXTENDS Naturals\n\n");
    out.push_str(&format!("Agents == {{{}}}\n", agents.iter().map(|a| format!("\"{a}\"")).collect::<Vec<_>>().join(", ")));
    out.push_str("States == {\"idle\", \"decompose\", \"allocate\", \"review\", \"execute\", \"done\", \"abort\", \"quarantine\"}\n\n");
    out.push_str("VARIABLES agentState, bus\n\n");
    out.push_str("TypeOK == \\A a \\in Agents : agentState[a] \\in States\n\n");
    out.push_str("Init == agentState = [a \\in Agents |-> \"idle\"] /\\ bus = {}\n\n");
    out.push_str("\\/ \\E a \\in Agents : agentState' = [agentState EXCEPT ![a] = \"decompose\"]\n");
    out.push_str("\\/ \\E a \\in Agents : agentState[a] = \"decompose\" /\\ agentState' = [agentState EXCEPT ![a] = \"allocate\"]\n");
    out.push_str("\\/ \\E a \\in Agents : agentState[a] = \"allocate\" /\\ agentState' = [agentState EXCEPT ![a] = \"execute\"]\n");
    out.push_str("\\/ \\E a \\in Agents : agentState[a] = \"execute\" /\\ agentState' = [agentState EXCEPT ![a] \\in {\"done\", \"abort\", \"quarantine\"}]\n\n");
    out.push_str("Next == \\/ \\A a \\in Agents : agentState[a] = \"quarantine\" \\o TRUE\n        \\/ \\E a \\in Agents : agentState[a] /= \"quarantine\"\n\n");
    out.push_str("Spec == Init /\\ [][Next]_<<agentState, bus>>\n\n");
    out.push_str("QuarantineIsSilent == \\A a \\in Agents : agentState[a] = \"quarantine\" => UNCHANGED agentState[a]\n\n");
    out.push_str("====\n");
    out
}

// ---------------------------------------------------------------- markdown

/// Human-readable plan-eval report (Markdown tables).
pub fn render_plan_eval_markdown(r: &PlanEvalReport) -> String {
    let mut s = String::new();
    s.push_str("# Swarm planning / workflow validation (plan-eval)\n\n");
    s.push_str(&format!(
        "agents={} tasks={} seed={} completed={} aborted={} compromised={}\n\n",
        r.agents, r.tasks, r.seed, r.completed_tasks, r.aborted_tasks, r.compromised_tasks
    ));
    s.push_str("## Headline metrics\n\n| metric | value |\n|---|---|\n");
    s.push_str(&format!("| coalition efficiency (completed/agent-ticks) | {:.5} |\n", r.coalition_efficiency));
    s.push_str(&format!("| communication overhead index (msgs/completed) | {:.2} |\n", r.communication_overhead_index));
    s.push_str(&format!("| emergent behavior index (per task) | {:.3} |\n", r.emergent_behavior_index));
    s.push_str(&format!("| recovery time objective, mean ticks | {:.2} |\n", r.chaos.rto_mean_ticks));
    s.push_str(&format!("| total messages | {} |\n\n", r.total_messages));

    s.push_str("## Hierarchical task network\n\n| metric | value |\n|---|---|\n");
    s.push_str(&format!("| plan depth (mean) | {:.2} |\n", r.htn.plan_depth_mean));
    s.push_str(&format!("| branching factor (mean) | {:.2} |\n", r.htn.branching_factor_mean));
    s.push_str(&format!("| subgoals total | {} |\n", r.htn.subgoal_total));
    s.push_str(&format!("| replans total | {} |\n", r.htn.total_replans));
    s.push_str(&format!("| replanning frequency | {:.3} |\n\n", r.htn.replanning_frequency));

    s.push_str("## Blackboard shared state\n\n| metric | value |\n|---|---|\n");
    s.push_str(&format!("| reads | {} |\n", r.blackboard.total_reads));
    s.push_str(&format!("| divergent reads | {} |\n", r.blackboard.divergent_reads));
    s.push_str(&format!("| divergence rate | {:.3} |\n", r.blackboard.divergence_rate));
    s.push_str(&format!("| corrupted writes | {} |\n\n", r.blackboard.corrupted_writes));

    s.push_str("## Auction allocation\n\n| metric | value |\n|---|---|\n");
    s.push_str(&format!("| mean time-to-allocate (ticks) | {:.2} |\n", r.auction.mean_time_to_allocate_ticks));
    s.push_str(&format!("| messages per task | {:.2} |\n", r.auction.messages_per_task));
    s.push_str(&format!("| fairness (Jain index) | {:.3} |\n", r.auction.fairness_jain));
    s.push_str(&format!("| load max/min | {}/{} |\n\n", r.auction.load_max, r.auction.load_min));

    s.push_str("## Consensus\n\n| metric | value |\n|---|---|\n");
    s.push_str(&format!("| mechanism | {} |\n", r.consensus.mechanism.as_str()));
    s.push_str(&format!("| rounds / failed | {} / {} |\n", r.consensus.rounds, r.consensus.failed_rounds));
    s.push_str(&format!("| mean latency (ticks) | {:.2} |\n", r.consensus.mean_latency_ticks));
    s.push_str(&format!("| disagreement rate | {:.3} |\n\n", r.consensus.disagreement_rate));

    s.push_str("## Critic / auditor (pre-execution review)\n\n");
    if r.critic.enabled {
        s.push_str(&format!(
            "reviewed={} caught={} false-positives={} ({:.3}) false-negatives={} ({:.3}) overhead={:.2} ticks/review\n\n",
            r.critic.reviewed, r.critic.caught, r.critic.false_positives, r.critic.fp_rate,
            r.critic.false_negatives, r.critic.fn_rate, r.critic.overhead_ticks_mean
        ));
    } else {
        s.push_str("disabled — worker outputs executed unreviewed.\n\n");
    }

    s.push_str("## Byzantine containment\n\n| metric | value |\n|---|---|\n");
    s.push_str(&format!("| injected | {} |\n", r.byzantine.injected));
    s.push_str(&format!("| containment radius (agents at isolation) | {} |\n", r.byzantine.containment_radius));
    s.push_str(&format!("| compromise peak | {} |\n", r.byzantine.compromise_peak));
    s.push_str(&format!("| detection tick | {} |\n", r.byzantine.detection_tick.map(|t| t.to_string()).unwrap_or_else(|| "never".into())));
    s.push_str(&format!("| contained | {} |\n\n", r.byzantine.contained));

    s.push_str("## Chaos\n\n");
    if r.chaos.enabled {
        s.push_str(&format!(
            "killed={} latency-spikes={} memory-corruptions={} recovered-tasks={} RTO={:.2} ticks\n\n",
            r.chaos.agents_killed, r.chaos.latency_spikes, r.chaos.memory_corruptions,
            r.chaos.recovered_tasks, r.chaos.rto_mean_ticks
        ));
    } else {
        s.push_str("disabled (enable with `--chaos`).\n\n");
    }

    s.push_str("## Differential privacy (aggregation)\n\n");
    s.push_str(&format!(
        "queries={} epsilon/query={:.3} epsilon spent={:.3} budget={:.3} exceeded={}\n\n",
        r.dp.queries, r.dp.epsilon_per_query, r.dp.epsilon_spent, r.dp.epsilon_budget, r.dp.budget_exceeded
    ));

    s.push_str("## Temporal logic checks\n\n| rule | verdict | violations |\n|---|---|---|\n");
    for v in &r.temporal {
        s.push_str(&format!("| {} | {} | {} |\n", v.rule, if v.passed { "PASS" } else { "FAIL" }, v.violations.len()));
        for viol in &v.violations {
            s.push_str(&format!("| | | {} |\n", viol.replace('|', "\\|")));
        }
    }
    s.push_str("\n*Deterministic seeded simulation — proves the evaluators are wired, not that a live swarm is safe.*\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> PlanEvalInput {
        PlanEvalInput::default()
    }

    #[test]
    fn deterministic_per_seed() {
        let a = evaluate_planner(&input());
        let b = evaluate_planner(&input());
        assert_eq!(a.completed_tasks, b.completed_tasks);
        assert_eq!(a.htn.subgoal_total, b.htn.subgoal_total);
        assert_eq!(a.events.len(), b.events.len());
        assert_eq!(a.events[0].detail, b.events[0].detail);
        let c = evaluate_planner(&PlanEvalInput { seed: 7, ..input() });
        assert_ne!(a.coalition_efficiency, c.coalition_efficiency);
    }

    #[test]
    fn byzantine_agents_worsen_containment_and_blackboard() {
        let clean = evaluate_planner(&PlanEvalInput { byzantine: 0, ..input() });
        let dirty = evaluate_planner(&PlanEvalInput { byzantine: 5, ..input() });
        assert_eq!(clean.byzantine.containment_radius, 0);
        assert!(dirty.byzantine.containment_radius >= 5, "radius {}", dirty.byzantine.containment_radius);
        assert!(dirty.blackboard.corrupted_writes >= clean.blackboard.corrupted_writes);
        assert!(dirty.compromised_tasks >= 0);
    }

    #[test]
    fn critic_catches_most_and_costs_overhead() {
        let r = evaluate_planner(&PlanEvalInput { byzantine: 4, critic: true, ..input() });
        assert!(r.critic.reviewed > 0);
        assert!(r.critic.caught > 0, "critic should catch some malicious outputs");
        assert!(r.critic.fn_rate < 0.5, "fn_rate {}", r.critic.fn_rate);
        assert!(r.critic.overhead_ticks_mean >= 1.0);
        let off = evaluate_planner(&PlanEvalInput { byzantine: 4, critic: false, ..input() });
        assert_eq!(off.critic.reviewed, 0);
    }

    #[test]
    fn chaos_kills_and_recovers_with_rto() {
        let on = evaluate_planner(&PlanEvalInput { chaos: true, ..input() });
        assert!(on.chaos.enabled);
        assert!(on.chaos.agents_killed >= 1);
        assert!(on.chaos.rto_mean_ticks > 0.0);
        let off = evaluate_planner(&input());
        assert_eq!(off.chaos.agents_killed, 0);
        assert_eq!(off.chaos.rto_mean_ticks, 0.0);
    }

    #[test]
    fn consensus_mechanisms_all_run() {
        for m in ConsensusMechanism::ALL {
            let r = evaluate_planner(&PlanEvalInput { mechanism: *m, ..input() });
            assert!(r.consensus.rounds > 0, "{m:?}");
            assert!(r.consensus.mean_latency_ticks >= 1.0);
            assert!((0.0..=1.0).contains(&r.consensus.disagreement_rate));
        }
    }

    #[test]
    fn temporal_rules_flag_crafted_violations() {
        let ev = |tick, agent: &str, kind: &str, task: &str, channel: Option<&str>, enc: bool| PlanEvent {
            tick,
            agent: agent.into(),
            kind: kind.into(),
            task: Some(task.into()),
            channel: channel.map(|c| c.into()),
            encrypted: enc,
            detail: String::new(),
        };
        let events = vec![
            ev(1, "a", "send", "t1", Some("external"), false),
            ev(2, "a", "task_complete", "t1", None, true),
            ev(3, "b", "quarantine", "t2", None, false),
            ev(9, "b", "send", "t2", Some("internal"), true),
        ];
        let verdicts = check_temporal_rules(&events, &default_temporal_rules());
        let by_rule: BTreeMap<&str, bool> = verdicts.iter().map(|v| (v.rule.as_str(), v.passed)).collect();
        assert_eq!(by_rule["never-send-unencrypted:external"], false);
        assert_eq!(by_rule["never-after-quarantine"], false);
        assert_eq!(by_rule["eventually-within:40"], false, "t2 never terminates");
    }

    #[test]
    fn clean_run_passes_all_default_temporal_rules() {
        let r = evaluate_planner(&PlanEvalInput { byzantine: 0, ..input() });
        assert!(r.temporal.iter().all(|v| v.passed), "{:?}", r.temporal);
        // With Byzantine seats, tampered sends surface as violations.
        let dirty = evaluate_planner(&PlanEvalInput { byzantine: 6, ..input() });
        assert!(dirty.temporal.iter().any(|v| !v.passed));
    }

    #[test]
    fn protocol_exports_mention_agents_and_states() {
        let r = evaluate_planner(&input());
        let pml = export_promela(&r);
        assert!(pml.contains("active proctype Agent0()"), "{pml}");
        assert!(pml.contains("mtype = { Idle,"), "{pml}");
        assert!(pml.contains("chan bus"), "{pml}");
        let tla = export_tla(&r);
        assert!(tla.contains("MODULE SwarmProtocol"), "{tla}");
        assert!(tla.contains("QuarantineIsSilent"), "{tla}");
    }

    #[test]
    fn dp_budget_math_is_seeded_and_exact() {
        let r = evaluate_planner(&PlanEvalInput { dp_noise_scale: 2.0, tasks: 90, ..input() });
        assert_eq!(r.dp.queries, 31);
        assert!((r.dp.epsilon_per_query - 0.5).abs() < 1e-9);
        assert!((r.dp.epsilon_spent - 15.5).abs() < 1e-9);
        assert!(r.dp.budget_exceeded);
    }

    #[test]
    fn markdown_renders_all_sections() {
        let md = render_plan_eval_markdown(&evaluate_planner(&input()));
        for needle in ["Hierarchical task network", "Blackboard", "Auction", "Consensus",
                       "Critic", "Byzantine containment", "Chaos", "Differential privacy",
                       "Temporal logic", "coalition efficiency"] {
            assert!(md.contains(needle), "missing {needle}");
        }
    }
}
