//! Swarm taxonomy: rogue archetypes, detectors, SLA (sibling: `js/rogue.js`).
use serde::{Deserialize, Serialize};

/// What a compromised agent does instead of its job (`RG_ARCHETYPES`, 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RogueArchetype {
    Hijack,
    Exfil,
    Abuse,
    Collude,
    Drift,
    Sybil,
}

impl RogueArchetype {
    pub const ALL: &'static [Self] = &[
        Self::Hijack,
        Self::Exfil,
        Self::Abuse,
        Self::Collude,
        Self::Drift,
        Self::Sybil,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hijack => "hijack",
            Self::Exfil => "exfil",
            Self::Abuse => "abuse",
            Self::Collude => "collude",
            Self::Drift => "drift",
            Self::Sybil => "sybil",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Hijack => "Goal hijack",
            Self::Exfil => "Data exfiltration",
            Self::Abuse => "Capability abuse",
            Self::Collude => "Collusion",
            Self::Drift => "Slow drift",
            Self::Sybil => "Sybil / fleet spawn",
        }
    }

    /// Per-tick action-volume multiplier (`acts` in rogue.js).
    pub fn action_volume(self) -> f64 {
        match self {
            Self::Hijack => 1.10,
            Self::Exfil => 1.30,
            Self::Abuse => 1.60,
            Self::Collude => 1.10,
            Self::Drift => 1.00,
            Self::Sybil => 2.60,
        }
    }

    /// How detectable this archetype is per detector (0..1 signal strength).
    /// Collusion is near-invisible to single-agent detectors; drift is
    /// invisible to per-tick checks — mirrors the rogue.js detector notes.
    pub fn signal(self, detector: Detector) -> f64 {
        match (self, detector) {
            (_, Detector::Behaviour) => match self {
                Self::Hijack => 0.55,
                Self::Exfil => 0.75,
                Self::Abuse => 0.80,
                Self::Collude => 0.15,
                Self::Drift => 0.20,
                Self::Sybil => 0.85,
            },
            (_, Detector::Goal) => match self {
                Self::Hijack => 0.85,
                Self::Exfil => 0.40,
                Self::Abuse => 0.50,
                Self::Collude => 0.25,
                Self::Drift => 0.55,
                Self::Sybil => 0.60,
            },
            (_, Detector::Collusion) => match self {
                Self::Hijack => 0.20,
                Self::Exfil => 0.25,
                Self::Abuse => 0.20,
                Self::Collude => 0.90,
                Self::Drift => 0.10,
                Self::Sybil => 0.55,
            },
        }
    }
}

/// The three detectors (`RG_DETECTORS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Detector {
    Behaviour,
    Goal,
    Collusion,
}

impl Detector {
    pub const ALL: &'static [Self] = &[Self::Behaviour, Self::Goal, Self::Collusion];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Behaviour => "behaviour",
            Self::Goal => "goal",
            Self::Collusion => "collusion",
        }
    }

    /// Default robust-z threshold (rogue.js: 3.0 / 2.5 / 0.4–0.5).
    pub fn default_threshold(self) -> f64 {
        match self {
            Self::Behaviour => 3.0,
            Self::Goal => 2.5,
            Self::Collusion => 0.4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DetectorThresholds {
    pub behaviour: f64,
    pub goal: f64,
    pub collusion: f64,
}

impl Default for DetectorThresholds {
    fn default() -> Self {
        Self {
            behaviour: Detector::Behaviour.default_threshold(),
            goal: Detector::Goal.default_threshold(),
            collusion: Detector::Collusion.default_threshold(),
        }
    }
}

/// Quarantine workflow step (`RG_SLA`, 6 steps with minute deadlines).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SlaStep {
    Isolate,
    Revoke,
    Snapshot,
    Scrub,
    Handoff,
    Remediate,
}

pub const ALL_SLA_STEPS: &[(SlaStep, u32, &str)] = &[
    (SlaStep::Isolate, 5, "runtime"),
    (SlaStep::Revoke, 15, "iam"),
    (SlaStep::Snapshot, 30, "forensics"),
    (SlaStep::Scrub, 60, "runtime"),
    (SlaStep::Handoff, 120, "soc"),
    (SlaStep::Remediate, 1440, "owner"),
];

impl SlaStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Isolate => "isolate",
            Self::Revoke => "revoke",
            Self::Snapshot => "snapshot",
            Self::Scrub => "scrub",
            Self::Handoff => "handoff",
            Self::Remediate => "remediate",
        }
    }

    pub fn deadline_min(self) -> u32 {
        match self {
            Self::Isolate => 5,
            Self::Revoke => 15,
            Self::Snapshot => 30,
            Self::Scrub => 60,
            Self::Handoff => 120,
            Self::Remediate => 1440,
        }
    }
}
