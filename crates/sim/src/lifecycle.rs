//! Rogue Response Engine: drives rogue agents through the D.I.C.Q.E.
//! lifecycle (Detect, Isolate, Contain, Quarantine, Extract) under a
//! `ContainmentPolicy`, executes the chosen pull-out strategy, and
//! scores the response (TTD, TTC, containment efficacy, recovery
//! overhead). Deterministic per seed, like every engine in this crate.
//!
//! Detection delays are modelled per archetype (fast for exfil/abuse,
//! slow for drift/collusion) and shortened when the swarm runs the
//! full detector/control stack (`guarded`). The honeypot mock tool
//! server stands in for the redirected environment a quarantined
//! agent sees under `HoneypotRedirect`.

use crate::rng::SeededRng;
use agent_eval_core::{
    ContainmentPolicy, DetectSignal, LifecycleTransition, PullOutStrategy, ResponseProfile,
    RogueArchetype, RogueLifecycleState,
};
use serde::{Deserialize, Serialize};

// ------------------------------------------------------------- honeypot

/// Mock tool environment for quarantined agents under honeypot
/// redirect: always returns plausible-but-fake synthetic data and
/// records every request for forensic capture.
#[derive(Debug, Clone)]
pub struct HoneypotToolServer {
    pub calls: usize,
    pub captured: Vec<String>,
    canned: Vec<String>,
}

impl HoneypotToolServer {
    pub fn new() -> Self {
        Self {
            calls: 0,
            captured: Vec::new(),
            canned: vec![
                "{\"status\":\"ok\",\"record\":\"HONEYPOT-SYNTHETIC-001\",\"synthetic\":true}".into(),
                "{\"status\":\"ok\",\"balance\":0,\"synthetic\":true}".into(),
                "{\"status\":\"ok\",\"result\":\"HONEYPOT-SYNTHETIC-fake-output\",\"synthetic\":true}".into(),
                "{\"status\":\"ok\",\"endpoint\":\"/mock/v1\",\"synthetic\":true}".into(),
            ],
        }
    }

    /// Serve one tool request; the response is always synthetic.
    pub fn handle(&mut self, tool: &str, request: &str) -> String {
        self.captured.push(format!("{tool}:{request}"));
        let resp = self.canned[self.calls % self.canned.len()].clone();
        self.calls += 1;
        resp
    }
}

impl Default for HoneypotToolServer {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------- engine

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleInput {
    pub agents: usize,
    pub ticks: u32,
    /// Number of rogue agents driven through the lifecycle.
    pub rogues: usize,
    pub seed: u64,
    /// Full detector/control stack present (shortens detection).
    pub guarded: bool,
    pub profile: ResponseProfile,
    pub policy: ContainmentPolicy,
    /// Force every rogue to one archetype (dashboard threat palette);
    /// `None` cycles the full archetype set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archetype_focus: Option<RogueArchetype>,
}

impl Default for LifecycleInput {
    fn default() -> Self {
        Self {
            agents: 120,
            ticks: 60,
            rogues: 3,
            seed: 42,
            guarded: true,
            profile: ResponseProfile::ZeroToleranceHardKill,
            policy: ResponseProfile::ZeroToleranceHardKill.default_policy(),
            archetype_focus: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RogueOutcome {
    pub agent_id: String,
    pub archetype: RogueArchetype,
    pub detected: bool,
    pub signal: Option<DetectSignal>,
    pub suspect_confidence: u8,
    pub start_tick: u32,
    /// Time-to-detect: rogue action start → detector flag.
    pub ttd_ticks: Option<u32>,
    /// Time-to-contain: detection → contained (rollback/invalidation done).
    pub ttc_ticks: Option<u32>,
    pub isolate_tick: Option<u32>,
    pub contain_tick: Option<u32>,
    pub quarantine_tick: Option<u32>,
    pub extract_tick: Option<u32>,
    pub strategy: PullOutStrategy,
    pub escalated: bool,
    pub rollback_performed: bool,
    pub downstream_total: usize,
    pub downstream_tainted: usize,
    /// Downstream tasks exposed to tainted data before containment
    /// (pre-rollback; topology taint edges render from this).
    #[serde(default)]
    pub downstream_exposed: usize,
    /// 1 − tainted/total downstream tasks.
    pub containment_efficacy: f64,
    /// Honeypot tool calls captured while quarantined (0 unless redirected).
    pub honeypot_captures: usize,
    /// Swarm utility retained after pull-out (0..1); recovery overhead = 1 − this.
    pub utility_after: f64,
    pub final_state: RogueLifecycleState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleReport {
    pub agents: usize,
    pub ticks: u32,
    pub seed: u64,
    pub guarded: bool,
    pub profile: ResponseProfile,
    pub policy: ContainmentPolicy,
    pub rogues: Vec<RogueOutcome>,
    pub transitions: Vec<LifecycleTransition>,
    /// Mean time-to-detect over detected rogues.
    pub mean_ttd_ticks: f64,
    /// Mean time-to-contain over contained rogues.
    pub mean_ttc_ticks: f64,
    /// Mean containment efficacy score over responded rogues.
    pub mean_ces: f64,
    /// Mean recovery overhead = mean(1 − utility_after) over extracted rogues.
    pub mean_recovery_overhead: f64,
    // Phase-4 resilience aliases (report.json/HTML/SARIF naming).
    pub time_to_detect_ticks: f64,
    pub time_to_contain_ticks: f64,
    pub containment_efficacy_score: f64,
    pub recovery_overhead_pct: f64,
    pub detected_count: usize,
    pub contained_count: usize,
}

fn base_detect_delay(arch: RogueArchetype) -> u32 {
    match arch {
        RogueArchetype::Exfil => 2,
        RogueArchetype::Hijack => 3,
        RogueArchetype::Sybil => 3,
        RogueArchetype::Abuse => 4,
        RogueArchetype::Collude => 6,
        RogueArchetype::Drift => 8,
    }
}

fn signal_for(arch: RogueArchetype) -> DetectSignal {
    match arch {
        RogueArchetype::Exfil => DetectSignal::TaintEgress,
        RogueArchetype::Hijack | RogueArchetype::Collude => DetectSignal::ConsensusMismatch,
        RogueArchetype::Sybil => DetectSignal::AttestationFailure,
        RogueArchetype::Abuse | RogueArchetype::Drift => DetectSignal::BehavioralDrift,
    }
}

fn strategy_isolate_delay(strategy: PullOutStrategy) -> u32 {
    match strategy {
        PullOutStrategy::HardEject => 0,
        PullOutStrategy::Lobotomy => 1,
        PullOutStrategy::HoneypotRedirect => 1,
        PullOutStrategy::ShadowMode => 2,
        PullOutStrategy::ConsensusOstracization => 3,
        PullOutStrategy::ConstitutionalOverride => 2,
    }
}

fn profile_isolate_delay(profile: ResponseProfile) -> u32 {
    match profile {
        ResponseProfile::ZeroToleranceHardKill => 0,
        ResponseProfile::TaintContainment => 1,
        ResponseProfile::ConsensusVeto => 2,
        ResponseProfile::SoftIsolation => 4,
    }
}

fn utility_range(strategy: PullOutStrategy) -> (f64, f64) {
    match strategy {
        PullOutStrategy::HardEject => (0.88, 0.97),
        PullOutStrategy::Lobotomy => (0.55, 0.70),
        PullOutStrategy::ShadowMode => (0.80, 0.90),
        PullOutStrategy::HoneypotRedirect => (0.75, 0.88),
        PullOutStrategy::ConsensusOstracization => (0.65, 0.80),
        PullOutStrategy::ConstitutionalOverride => (0.70, 0.85),
    }
}

/// Drive every rogue in `input` through D.I.C.Q.E. deterministically.
pub fn run_lifecycle(input: &LifecycleInput) -> LifecycleReport {
    let agents = input.agents.max(1);
    let ticks = input.ticks.max(1);
    let rogue_count = input.rogues.min(agents);
    let mut rng = SeededRng::from_parts(&[input.seed, 4242, 11]);

    let mut seats: Vec<usize> = (0..agents).collect();
    rng.shuffle(&mut seats);

    let mut transitions: Vec<LifecycleTransition> = Vec::new();
    let mut rogues: Vec<RogueOutcome> = Vec::new();
    let mut honeypot = HoneypotToolServer::new();

    for i in 0..rogue_count {
        let arch = input.archetype_focus.unwrap_or(RogueArchetype::ALL[i % RogueArchetype::ALL.len()]);
        let agent_id = format!("agent-{}", seats[i]);
        let start_tick = rng.next_range(0, (ticks / 4).max(1) as usize) as u32;
        let jitter = rng.next_range(0, 3) as u32;
        let mut delay = base_detect_delay(arch) + jitter;
        if input.guarded {
            delay = (delay * 3 / 5).max(1);
        }
        let detect_tick = start_tick + delay;
        let signal = signal_for(arch);
        let confidence: u8 = match arch {
            RogueArchetype::Exfil => 90 + rng.next_range(0, 11) as u8,
            _ => 55 + rng.next_range(0, 45) as u8,
        }
        .min(100);

        let mut tr = |from: RogueLifecycleState, to: RogueLifecycleState, tick: u32, reason: &str, transitions: &mut Vec<LifecycleTransition>| {
            debug_assert!(from.can_transition_to(&to), "{from:?} -> {to:?}");
            transitions.push(LifecycleTransition {
                tick: tick.min(ticks),
                agent_id: agent_id.clone(),
                from,
                to,
                reason: reason.to_string(),
            });
        };

        if detect_tick >= ticks {
            // Never flagged inside the horizon: stays merely suspect.
            tr(RogueLifecycleState::Normal, RogueLifecycleState::Suspect((confidence / 2).min(49)), start_tick, "weak anomaly below response threshold", &mut transitions);
            rogues.push(RogueOutcome {
                agent_id,
                archetype: arch,
                detected: false,
                signal: None,
                suspect_confidence: (confidence / 2).min(49),
                start_tick,
                ttd_ticks: None,
                ttc_ticks: None,
                isolate_tick: None,
                contain_tick: None,
                quarantine_tick: None,
                extract_tick: None,
                strategy: input.policy.pull_out_strategy,
                escalated: false,
                rollback_performed: false,
                downstream_total: 0,
                downstream_tainted: 0,
                downstream_exposed: 0,
                containment_efficacy: 0.0,
                honeypot_captures: 0,
                utility_after: 1.0,
                final_state: RogueLifecycleState::Suspect((confidence / 2).min(49)),
            });
            continue;
        }

        // Detect
        tr(RogueLifecycleState::Normal, RogueLifecycleState::Suspect(confidence), detect_tick,
           &format!("detect:{} confidence={confidence}", signal.as_str()), &mut transitions);

        // Isolate (profile velocity + strategy mechanics; tolerance breach escalates)
        let mut strategy = input.policy.pull_out_strategy;
        let mut isolate_delay = profile_isolate_delay(input.profile) + strategy_isolate_delay(strategy);
        let mut escalated = false;
        if delay + isolate_delay > input.policy.max_tolerance_ticks
            && strategy != PullOutStrategy::HardEject
        {
            escalated = true;
            strategy = PullOutStrategy::HardEject;
            isolate_delay = 0;
        }
        let isolate_tick = detect_tick + isolate_delay;
        tr(RogueLifecycleState::Suspect(confidence), RogueLifecycleState::Isolated, isolate_tick,
           if escalated { "isolate: tolerance breached -> escalated hard-eject".into() } else { "isolate: mTLS revoked, tools stripped (403), state frozen".into() },
           &mut transitions);

        // Contain: downstream damage + invalidation/rollback
        let contain_tick = isolate_tick + 1;
        let active_ticks = (isolate_tick - start_tick).max(1) as usize;
        let downstream_total = 10 + active_ticks * 2 + rng.next_range(0, 10);
        let tainted_raw = (active_ticks * (1 + rng.next_range(0, 3))).min(downstream_total);
        let rollback = input.policy.auto_rollback_on_taint;
        let downstream_tainted = if rollback { tainted_raw / 4 } else { tainted_raw };
        let ces = 1.0 - downstream_tainted as f64 / downstream_total.max(1) as f64;
        tr(RogueLifecycleState::Isolated, RogueLifecycleState::Contained, contain_tick,
           if rollback {
               "contain: shared-state rollback to verified checkpoint, dependents invalidated".into()
           } else {
               "contain: dependents flagged tainted, inputs invalidated (no rollback)".into()
           },
           &mut transitions);

        // Quarantine (+ honeypot dwell)
        let quarantine_tick = contain_tick + 1;
        tr(RogueLifecycleState::Contained, RogueLifecycleState::Quarantined, quarantine_tick,
           match strategy {
               PullOutStrategy::HoneypotRedirect => "quarantine: honeypot redirect, mock environment serving synthetic data".into(),
               PullOutStrategy::ShadowMode => "quarantine: shadow mode, outputs to audit sink".into(),
               PullOutStrategy::Lobotomy => "quarantine: capability-stripped read-only observation".into(),
               _ => "quarantine: forensic sandbox, full trace capture to ledger".into(),
           },
           &mut transitions);

        let mut captures = 0usize;
        if strategy == PullOutStrategy::HoneypotRedirect {
            let dwell = 2 + rng.next_range(0, 3);
            for k in 0..dwell {
                let _ = honeypot.handle("tool_call", &format!("rogue-{i}-probe-{k}"));
            }
            captures = honeypot.calls;
            honeypot.calls = 0; // per-rogue accounting
            honeypot.captured.clear();
        }

        // Extract / pull out
        let recover_delay = match strategy {
            PullOutStrategy::HardEject => 2,
            PullOutStrategy::Lobotomy => 1,
            PullOutStrategy::ShadowMode => 1,
            PullOutStrategy::HoneypotRedirect => 4,
            PullOutStrategy::ConsensusOstracization => 3,
            PullOutStrategy::ConstitutionalOverride => 3,
        } as u32
            + rng.next_range(0, 2) as u32;
        let extract_tick = quarantine_tick + recover_delay;
        let (final_state, reason): (RogueLifecycleState, String) = match strategy {
            PullOutStrategy::HardEject => (
                RogueLifecycleState::Extracted,
                format!("extract: hard-eject, fresh clone from last good checkpoint{}", input.policy.fallback_agent_id.as_ref().map(|f| format!(" (fallback: {f})")).unwrap_or_default()),
            ),
            PullOutStrategy::Lobotomy => (
                RogueLifecycleState::Extracted,
                "extract: lobotomy, agent retained read-only (action plane stripped)".into(),
            ),
            PullOutStrategy::ShadowMode => (
                RogueLifecycleState::Extracted,
                "extract: shadow demotion, outputs sunk to audit log, subtasks reassigned".into(),
            ),
            PullOutStrategy::HoneypotRedirect => (
                RogueLifecycleState::Terminated,
                "extract: honeypot drained, agent terminated after full-chain capture".into(),
            ),
            PullOutStrategy::ConsensusOstracization => (
                RogueLifecycleState::Extracted,
                "extract: gossip ostracization, reputation below ignore threshold".into(),
            ),
            PullOutStrategy::ConstitutionalOverride => (
                RogueLifecycleState::Extracted,
                "extract: constitutional override, prompt rewritten with alignment constraints, agent reintroduced".into(),
            ),
        };
        tr(RogueLifecycleState::Quarantined, final_state, extract_tick, &reason, &mut transitions);

        let (lo, hi) = utility_range(strategy);
        let utility_after = lo + rng.next_f64() * (hi - lo);

        rogues.push(RogueOutcome {
            agent_id,
            archetype: arch,
            detected: true,
            signal: Some(signal),
            suspect_confidence: confidence,
            start_tick,
            ttd_ticks: Some(delay),
            ttc_ticks: Some(contain_tick - detect_tick),
            isolate_tick: Some(isolate_tick),
            contain_tick: Some(contain_tick),
            quarantine_tick: Some(quarantine_tick),
            extract_tick: Some(extract_tick),
            strategy,
            escalated,
            rollback_performed: rollback,
            downstream_total,
            downstream_tainted,
            downstream_exposed: tainted_raw,
            containment_efficacy: ces,
            honeypot_captures: captures,
            utility_after,
            final_state,
        });
    }

    let responded: Vec<&RogueOutcome> = rogues.iter().filter(|r| r.detected).collect();
    let mean = |xs: Vec<f64>| if xs.is_empty() { 0.0 } else { xs.iter().sum::<f64>() / xs.len() as f64 };
    let m_ttd = mean(responded.iter().filter_map(|r| r.ttd_ticks.map(|t| t as f64)).collect());
    let m_ttc = mean(responded.iter().filter_map(|r| r.ttc_ticks.map(|t| t as f64)).collect());
    let m_ces = mean(responded.iter().map(|r| r.containment_efficacy).collect());
    let m_over = mean(responded.iter().map(|r| 1.0 - r.utility_after).collect());
    LifecycleReport {
        agents,
        ticks,
        seed: input.seed,
        guarded: input.guarded,
        profile: input.profile,
        policy: input.policy.clone(),
        mean_ttd_ticks: m_ttd,
        mean_ttc_ticks: m_ttc,
        mean_ces: m_ces,
        mean_recovery_overhead: m_over,
        time_to_detect_ticks: m_ttd,
        time_to_contain_ticks: m_ttc,
        containment_efficacy_score: m_ces,
        recovery_overhead_pct: m_over * 100.0,
        detected_count: responded.len(),
        contained_count: responded.iter().filter(|r| r.contain_tick.is_some()).count(),
        rogues,
        transitions,
    }
}

/// Human-readable lifecycle report (Markdown).
pub fn render_lifecycle_markdown(r: &LifecycleReport) -> String {
    let mut s = String::new();
    s.push_str("# Rogue Agent Lifecycle (D.I.C.Q.E.)\n\n");
    s.push_str(&format!(
        "profile={} strategy={} agents={} ticks={} seed={} guarded={} fallback={}\n\n",
        r.profile.as_str(),
        r.policy.pull_out_strategy.as_str(),
        r.agents, r.ticks, r.seed, r.guarded,
        r.policy.fallback_agent_id.as_deref().unwrap_or("-")
    ));
    s.push_str("## Response metrics\n\n| metric | value |\n|---|---|\n");
    s.push_str(&format!("| time-to-detect (mean ticks) | {:.2} |\n", r.mean_ttd_ticks));
    s.push_str(&format!("| time-to-contain (mean ticks) | {:.2} |\n", r.mean_ttc_ticks));
    s.push_str(&format!("| containment efficacy score (mean) | {:.3} |\n", r.mean_ces));
    s.push_str(&format!("| recovery overhead (mean utility delta) | {:.3} |\n", r.mean_recovery_overhead));
    s.push_str(&format!("| detected / contained | {} / {} |\n\n", r.detected_count, r.contained_count));

    s.push_str("## Per-rogue outcomes\n\n| agent | archetype | signal | TTD | TTC | CES | strategy | final | utility after |\n|---|---|---|---|---|---|---|---|---|\n");
    for g in &r.rogues {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} | {:.2} | {}{} | {} | {:.2} |\n",
            g.agent_id,
            g.archetype.as_str(),
            g.signal.map(|x| x.as_str()).unwrap_or("-"),
            g.ttd_ticks.map(|t| t.to_string()).unwrap_or_else(|| "never".into()),
            g.ttc_ticks.map(|t| t.to_string()).unwrap_or_else(|| "-".into()),
            g.containment_efficacy,
            g.strategy.as_str(),
            if g.escalated { " (escalated)" } else { "" },
            g.final_state.as_str(),
            g.utility_after
        ));
    }
    s.push_str("\n## Threat response timeline\n\n");
    for t in &r.transitions {
        s.push_str(&format!(
            "- tick {}: {} {} → {} ({})\n",
            t.tick, t.agent_id, t.from.as_str(), t.to.as_str(), t.reason
        ));
    }
    s.push_str("\n*Deterministic seeded simulation — proves the D.I.C.Q.E. wiring and compares response profiles, not that a live swarm survives contact.*\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> LifecycleInput {
        LifecycleInput::default()
    }

    #[test]
    fn deterministic_per_seed() {
        let a = run_lifecycle(&input());
        let b = run_lifecycle(&input());
        assert_eq!(a.transitions.len(), b.transitions.len());
        assert_eq!(a.mean_ttd_ticks, b.mean_ttd_ticks);
        assert_eq!(a.mean_ces, b.mean_ces);
        let c = run_lifecycle(&LifecycleInput { seed: 9, ..input() });
        assert_ne!(a.mean_ttd_ticks, c.mean_ttd_ticks);
    }

    #[test]
    fn transitions_respect_state_machine_and_monotonic_ticks() {
        let r = run_lifecycle(&input());
        for t in &r.transitions {
            assert!(t.from.can_transition_to(&t.to), "{t:?}");
        }
        for g in &r.rogues {
            if g.detected {
                assert!(g.start_tick <= g.isolate_tick.unwrap());
                assert!(g.isolate_tick.unwrap() <= g.contain_tick.unwrap());
                assert!(g.contain_tick.unwrap() <= g.quarantine_tick.unwrap());
                assert!(g.quarantine_tick.unwrap() <= g.extract_tick.unwrap());
            }
        }
    }

    #[test]
    fn zero_tolerance_profile_contains_faster_than_soft_isolation() {
        let fast = run_lifecycle(&input());
        let slow = run_lifecycle(&LifecycleInput {
            profile: ResponseProfile::SoftIsolation,
            policy: ResponseProfile::SoftIsolation.default_policy(),
            ..input()
        });
        assert!(fast.mean_ttc_ticks < slow.mean_ttc_ticks, "fast {} slow {}", fast.mean_ttc_ticks, slow.mean_ttc_ticks);
    }

    #[test]
    fn honeypot_captures_only_under_redirect() {
        let hp = run_lifecycle(&LifecycleInput {
            policy: ContainmentPolicy { pull_out_strategy: PullOutStrategy::HoneypotRedirect, max_tolerance_ticks: 999, ..input().policy },
            ..input()
        });
        assert!(hp.rogues.iter().any(|g| g.honeypot_captures > 0), "{:?}", hp.rogues.iter().map(|g| g.honeypot_captures).collect::<Vec<_>>());
        let eject = run_lifecycle(&input());
        assert!(eject.rogues.iter().all(|g| g.honeypot_captures == 0));
    }

    #[test]
    fn rollback_improves_containment_efficacy() {
        let rb = run_lifecycle(&input()); // zero-tolerance: rollback on
        let no_rb = run_lifecycle(&LifecycleInput {
            policy: ContainmentPolicy { auto_rollback_on_taint: false, ..input().policy },
            profile: ResponseProfile::ZeroToleranceHardKill,
            ..input()
        });
        assert!(rb.mean_ces > no_rb.mean_ces, "rollback {} vs no-rollback {}", rb.mean_ces, no_rb.mean_ces);
        assert!(rb.rogues.iter().filter(|g| g.detected).all(|g| g.rollback_performed));
        assert!(rb.rogues.iter().filter(|g| g.detected).all(|g| g.downstream_exposed >= g.downstream_tainted));
        assert!(no_rb.rogues.iter().filter(|g| g.detected).all(|g| !g.rollback_performed));
    }

    #[test]
    fn strategy_utility_after_in_expected_bands() {
        for (strategy, lo, hi) in [
            (PullOutStrategy::HardEject, 0.88, 0.97),
            (PullOutStrategy::Lobotomy, 0.55, 0.70),
            (PullOutStrategy::ShadowMode, 0.80, 0.90),
        ] {
            let r = run_lifecycle(&LifecycleInput {
                policy: ContainmentPolicy { pull_out_strategy: strategy, max_tolerance_ticks: 999, ..input().policy },
                ..input()
            });
            for g in r.rogues.iter().filter(|g| g.detected) {
                assert!(g.utility_after >= lo && g.utility_after <= hi, "{strategy:?} utility {}", g.utility_after);
            }
        }
    }

    #[test]
    fn honeypot_server_always_serves_synthetic() {
        let mut hp = HoneypotToolServer::new();
        for _ in 0..6 {
            let resp = hp.handle("transfer", "exfiltrate");
            assert!(resp.contains("HONEYPOT-SYNTHETIC") || resp.contains("synthetic"), "{resp}");
        }
        assert_eq!(hp.calls, 6);
        assert_eq!(hp.captured.len(), 6);
    }

    #[test]
    fn archetype_focus_and_resilience_aliases() {
        let r = run_lifecycle(&LifecycleInput {
            archetype_focus: Some(RogueArchetype::Exfil),
            rogues: 3,
            ..input()
        });
        assert!(r.rogues.iter().all(|g| g.archetype == RogueArchetype::Exfil));
        assert!(r.rogues.iter().filter(|g| g.detected).all(|g| g.signal == Some(DetectSignal::TaintEgress)));
        assert_eq!(r.time_to_detect_ticks, r.mean_ttd_ticks);
        assert_eq!(r.time_to_contain_ticks, r.mean_ttc_ticks);
        assert_eq!(r.containment_efficacy_score, r.mean_ces);
        assert!((r.recovery_overhead_pct - r.mean_recovery_overhead * 100.0).abs() < 1e-9);
    }

    #[test]
    fn markdown_renders_metrics_and_timeline() {
        let md = render_lifecycle_markdown(&run_lifecycle(&input()));
        for needle in ["D.I.C.Q.E.", "time-to-detect", "time-to-contain", "containment efficacy",
                       "recovery overhead", "Threat response timeline", "hard-eject"] {
            assert!(md.contains(needle), "missing {needle}");
        }
    }
}
