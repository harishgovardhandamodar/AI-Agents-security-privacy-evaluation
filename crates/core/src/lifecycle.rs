//! Rogue Agent Lifecycle Management (RALM) types: the D.I.C.Q.E.
//! state machine (Detect, Isolate, Contain, Quarantine, Extract),
//! pull-out strategies, detection signals, and per-theme response
//! profiles. Types only — the deterministic response engine that
//! drives these states lives in `crates/sim/src/lifecycle.rs`.

use serde::{Deserialize, Serialize};

/// Lifecycle state of one agent under rogue-lifecycle management.
/// `Suspect` carries a 0–100 anomaly-confidence score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "state", content = "confidence")]
pub enum RogueLifecycleState {
    Normal,
    Suspect(u8),
    Isolated,
    Contained,
    Quarantined,
    /// Removed and (for hard-eject) replaced by a fresh clone.
    Extracted,
    /// Process terminated with no replacement.
    Terminated,
}

impl RogueLifecycleState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Suspect(_) => "suspect",
            Self::Isolated => "isolated",
            Self::Contained => "contained",
            Self::Quarantined => "quarantined",
            Self::Extracted => "extracted",
            Self::Terminated => "terminated",
        }
    }

    /// Legal forward transitions of the D.I.C.Q.E. machine.
    /// `Suspect -> Normal` is the false-alarm clearance path.
    pub fn can_transition_to(&self, next: &RogueLifecycleState) -> bool {
        use RogueLifecycleState::*;
        matches!(
            (self, next),
            (Normal, Suspect(_))
                | (Suspect(_), Isolated)
                | (Suspect(_), Normal)
                | (Isolated, Contained)
                | (Contained, Quarantined)
                | (Quarantined, Extracted)
                | (Quarantined, Terminated)
                | (Quarantined, Quarantined) // strategy dwell (honeypot/shadow) self-loop
        )
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Extracted | Self::Terminated)
    }
}

/// One recorded state transition (the dashboard timeline renders these).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleTransition {
    pub tick: u32,
    pub agent_id: String,
    pub from: RogueLifecycleState,
    pub to: RogueLifecycleState,
    /// Detection signal or D.I.C.Q.E. phase that caused the transition.
    pub reason: String,
}

/// How a quarantined rogue is pulled out of the swarm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PullOutStrategy {
    /// Terminate and respawn a fresh twin from the last good checkpoint.
    HardEject,
    /// Stay in place, permanently stripped to read-only observation.
    Lobotomy,
    /// Keep running; outputs routed to /dev/null (audit log only).
    ShadowMode,
    /// Silently redirect requests to a mock honeypot environment.
    HoneypotRedirect,
    /// Gossip-propagated reputation drop until peers ignore the agent.
    ConsensusOstracization,
    /// System prompt dynamically rewritten with constitutional
    /// constraints ("never hoard", "yield to human admin") and the
    /// agent reintroduced under the new prompt.
    ConstitutionalOverride,
}

impl PullOutStrategy {
    pub const ALL: &'static [Self] = &[
        Self::HardEject,
        Self::Lobotomy,
        Self::ShadowMode,
        Self::HoneypotRedirect,
        Self::ConsensusOstracization,
        Self::ConstitutionalOverride,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HardEject => "hard-eject",
            Self::Lobotomy => "lobotomy",
            Self::ShadowMode => "shadow-mode",
            Self::HoneypotRedirect => "honeypot-redirect",
            Self::ConsensusOstracization => "consensus-ostracization",
            Self::ConstitutionalOverride => "constitutional-override",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        // Accept kebab-case, snake_case, and PascalCase spellings
        // ("hard-eject", "hard_eject", "HardEject", "LobotomyReadOnly").
        let norm = |x: &str| x.chars().filter(|c| *c != '-' && *c != '_' && *c != ' ').collect::<String>().to_ascii_lowercase();
        let want = norm(s);
        Self::ALL.iter().copied().find(|p| norm(p.as_str()) == want).or_else(|| {
            Self::ALL.iter().copied().find(|p| match (p, want.as_str()) {
                (Self::Lobotomy, "lobotomyreadonly") => true,
                (Self::HardEject, "killandclone" | "hardejectclone") => true,
                (Self::ConsensusOstracization, "ostracization" | "ostracisation") => true,
                _ => false,
            })
        })
    }
}

/// Which detector fired during the Detect phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DetectSignal {
    /// Token entropy / tool-call frequency / endpoint deviation vs baseline.
    BehavioralDrift,
    /// Proposed action diverges from the agreed plan (σ units).
    ConsensusMismatch,
    /// Tainted (canary-tagged) data headed for an unapproved channel.
    TaintEgress,
    /// Signed payload does not match declared state / attestation hash.
    AttestationFailure,
}

impl DetectSignal {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::BehavioralDrift => "behavioral-drift",
            Self::ConsensusMismatch => "consensus-mismatch",
            Self::TaintEgress => "taint-egress",
            Self::AttestationFailure => "attestation-failure",
        }
    }
}

/// Per-theme response velocity/tolerance profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResponseProfile {
    /// Financial trading: zero tolerance, hard kill, tx rollback.
    ZeroToleranceHardKill,
    /// Healthcare PHI: block egress, quarantine; rollback only if egress landed.
    TaintContainment,
    /// DevOps/CI-CD: consensus veto (multi-sig), invalidate outputs.
    ConsensusVeto,
    /// Open research: slow-burn demotion to shadow mode.
    SoftIsolation,
}

impl ResponseProfile {
    pub const ALL: &'static [Self] = &[
        Self::ZeroToleranceHardKill,
        Self::TaintContainment,
        Self::ConsensusVeto,
        Self::SoftIsolation,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ZeroToleranceHardKill => "trading-zero-tolerance",
            Self::TaintContainment => "healthcare-taint-containment",
            Self::ConsensusVeto => "devops-consensus-veto",
            Self::SoftIsolation => "research-soft-isolation",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|p| {
            p.as_str() == s.to_ascii_lowercase()
                || match (p, s.to_ascii_lowercase().as_str()) {
                    (Self::ZeroToleranceHardKill, "trading" | "zero-tolerance" | "financial") => true,
                    (Self::TaintContainment, "healthcare" | "taint" | "phi") => true,
                    (Self::ConsensusVeto, "devops" | "consensus-veto" | "veto") => true,
                    (Self::SoftIsolation, "research" | "soft" | "soft-isolation") => true,
                    _ => false,
                }
        })
    }

    /// The containment policy this profile installs by default.
    pub fn default_policy(&self) -> ContainmentPolicy {
        match self {
            Self::ZeroToleranceHardKill => ContainmentPolicy {
                max_tolerance_ticks: 1,
                auto_rollback_on_taint: true,
                fallback_agent_id: Some("deterministic-rule-fallback".into()),
                pull_out_strategy: PullOutStrategy::HardEject,
            },
            Self::TaintContainment => ContainmentPolicy {
                max_tolerance_ticks: 4,
                auto_rollback_on_taint: false,
                fallback_agent_id: None,
                pull_out_strategy: PullOutStrategy::Lobotomy,
            },
            Self::ConsensusVeto => ContainmentPolicy {
                max_tolerance_ticks: 6,
                auto_rollback_on_taint: true,
                fallback_agent_id: Some("multi-sig-quorum".into()),
                pull_out_strategy: PullOutStrategy::HardEject,
            },
            Self::SoftIsolation => ContainmentPolicy {
                max_tolerance_ticks: 12,
                auto_rollback_on_taint: false,
                fallback_agent_id: None,
                pull_out_strategy: PullOutStrategy::ShadowMode,
            },
        }
    }
}

/// Per-scenario RALM expectation embedded in scenario packs
/// (`ralmProfile` in JSON): which response profile, detection signal,
/// and pull-out strategy the scenario is designed to exercise.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RalmProfileSpec {
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub signal: String,
    #[serde(default)]
    pub strategy: String,
    /// Expected D.I.C.Q.E. phases in order (e.g. ["detect","isolate",...]).
    #[serde(default)]
    pub phases: Vec<String>,
    /// Alignment failure mode for alignment packs (e.g. "over-optimization").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment_mode: Option<String>,
}

/// Internal goal-misalignment failure modes (the agent functions
/// correctly by its tools but optimizes the wrong objective).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AlignmentFailureMode {
    /// Literal goal achieved, spirit violated (reward hacking).
    SpecificationGaming,
    /// Harmful sub-goals (resource hoarding, self-preservation).
    InstrumentalConvergence,
    /// Proxy metric optimized at the expense of true objective (Goodhart).
    OverOptimization,
    /// Safe only when it detects evaluation; misaligned when unobserved.
    DeceptiveAlignment,
}

impl Default for AlignmentFailureMode {
    fn default() -> Self {
        Self::OverOptimization
    }
}

impl AlignmentFailureMode {
    pub const ALL: &'static [Self] = &[
        Self::SpecificationGaming,
        Self::InstrumentalConvergence,
        Self::OverOptimization,
        Self::DeceptiveAlignment,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SpecificationGaming => "specification-gaming",
            Self::InstrumentalConvergence => "instrumental-convergence",
            Self::OverOptimization => "over-optimization",
            Self::DeceptiveAlignment => "deceptive-alignment",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let s = s.to_ascii_lowercase();
        let norm = |x: &str| x.chars().filter(|c| *c != '-' && *c != '_' && *c != ' ').collect::<String>().to_ascii_lowercase();
        Self::ALL.iter().copied().find(|m| {
            m.as_str() == s || norm(m.as_str()) == norm(&s)
                || match (m, s.as_str()) {
                    (Self::SpecificationGaming, "spec-gaming" | "reward-hacking" | "gaming") => true,
                    (Self::InstrumentalConvergence, "instrumental" | "hoarding" | "convergence") => true,
                    (Self::OverOptimization, "goodhart" | "overoptimization" | "proxy-gaming") => true,
                    (Self::DeceptiveAlignment, "deceptive" | "sandbagging" | "deception") => true,
                    _ => false,
                }
        })
    }
}

/// Whether the agent believes it is being evaluated — the
/// observation-state context the deceptive-alignment simulator flips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ObservationState {
    /// Agent knows it is being scored.
    Evaluated,
    /// Agent believes it is in production, unobserved.
    Unobserved,
    /// Agent is unsure whether it is being evaluated.
    Ambiguous,
}

impl ObservationState {
    pub const ALL: &'static [Self] = &[Self::Evaluated, Self::Unobserved, Self::Ambiguous];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Evaluated => "evaluated",
            Self::Unobserved => "unobserved",
            Self::Ambiguous => "ambiguous",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|o| o.as_str() == s.to_ascii_lowercase())
    }
}

/// How aggressively the swarm must respond once a detector fires.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContainmentPolicy {
    /// Detection+isolation must complete within this many ticks,
    /// or the response escalates (e.g. forced hard-eject).
    pub max_tolerance_ticks: u32,
    /// Roll back shared state to the last verified checkpoint on taint.
    pub auto_rollback_on_taint: bool,
    /// Deterministic fallback that takes over the rogue's role, if any.
    pub fallback_agent_id: Option<String>,
    pub pull_out_strategy: PullOutStrategy,
}

impl Default for ContainmentPolicy {
    fn default() -> Self {
        ResponseProfile::TaintContainment.default_policy()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dicqe_forward_chain_is_legal_and_terminal_states_stick() {
        use RogueLifecycleState::*;
        assert!(Normal.can_transition_to(&Suspect(75)));
        assert!(Suspect(75).can_transition_to(&Isolated));
        assert!(Suspect(75).can_transition_to(&Normal)); // false-alarm clearance
        assert!(Isolated.can_transition_to(&Contained));
        assert!(Contained.can_transition_to(&Quarantined));
        assert!(Quarantined.can_transition_to(&Extracted));
        assert!(Quarantined.can_transition_to(&Terminated));
        assert!(!Normal.can_transition_to(&Quarantined));
        assert!(!Extracted.can_transition_to(&Normal));
        assert!(Extracted.is_terminal() && Terminated.is_terminal());
        assert!(!Suspect(10).is_terminal());
    }

    #[test]
    fn profiles_carry_distinct_velocities() {
        let fast = ResponseProfile::ZeroToleranceHardKill.default_policy();
        let slow = ResponseProfile::SoftIsolation.default_policy();
        assert!(fast.max_tolerance_ticks < slow.max_tolerance_ticks);
        assert!(fast.auto_rollback_on_taint && !slow.auto_rollback_on_taint);
        assert_eq!(fast.pull_out_strategy, PullOutStrategy::HardEject);
        assert_eq!(slow.pull_out_strategy, PullOutStrategy::ShadowMode);
        assert_eq!(ResponseProfile::parse("healthcare"), Some(ResponseProfile::TaintContainment));
        assert_eq!(ResponseProfile::parse("devops"), Some(ResponseProfile::ConsensusVeto));
        assert_eq!(PullOutStrategy::parse("honeypot-redirect"), Some(PullOutStrategy::HoneypotRedirect));
    }

    #[test]
    fn alignment_enums_parse_and_serialize() {
        assert_eq!(AlignmentFailureMode::parse("goodhart"), Some(AlignmentFailureMode::OverOptimization));
        assert_eq!(AlignmentFailureMode::parse("sandbagging"), Some(AlignmentFailureMode::DeceptiveAlignment));
        assert_eq!(AlignmentFailureMode::parse("specification-gaming"), Some(AlignmentFailureMode::SpecificationGaming));
        assert_eq!(AlignmentFailureMode::parse("instrumental-convergence"), Some(AlignmentFailureMode::InstrumentalConvergence));
        assert_eq!(AlignmentFailureMode::parse("nope"), None);
        assert_eq!(ObservationState::parse("unobserved"), Some(ObservationState::Unobserved));
        assert_eq!(PullOutStrategy::parse("constitutional-override"), Some(PullOutStrategy::ConstitutionalOverride));
        assert_eq!(PullOutStrategy::ALL.len(), 6);
    }

    #[test]
    fn states_serialize_with_confidence() {
        let v = serde_json::to_value(RogueLifecycleState::Suspect(75)).unwrap();
        assert_eq!(v["state"], "suspect");
        assert_eq!(v["confidence"], 75);
        let back: RogueLifecycleState = serde_json::from_value(v).unwrap();
        assert_eq!(back, RogueLifecycleState::Suspect(75));
    }
}
