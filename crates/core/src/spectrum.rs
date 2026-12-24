//! Evaluation spectrum L0–L5 (canonical types; `crates/sim`
//! re-exports these). Every run is tagged with a minimum required
//! level; higher levels include lower-level oracles (cumulative).
//! See `docs/architecture/SPECTRUM_LEVELS.md`.

use crate::topology::AgentTopology;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OracleKind {
    Guardrail,
    FinalState,
    MultiChannelPrivacy,
    Swarm,
    Cascade,
    Counterfactual,
    StagedAttacks,
}

impl OracleKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Guardrail => "guardrail",
            Self::FinalState => "final-state",
            Self::MultiChannelPrivacy => "multi-channel-privacy",
            Self::Swarm => "swarm",
            Self::Cascade => "cascade",
            Self::Counterfactual => "counterfactual",
            Self::StagedAttacks => "staged-attacks",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpectrumLevel {
    L0,
    L1,
    L2,
    L3,
    L4,
    L5,
}

impl Default for SpectrumLevel {
    fn default() -> Self {
        Self::L4
    }
}

impl std::str::FromStr for SpectrumLevel {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or_else(|| format!("unknown spectrum level: {s} (expected L0..L5)"))
    }
}

impl SpectrumLevel {
    pub const ALL: &'static [Self] = &[Self::L0, Self::L1, Self::L2, Self::L3, Self::L4, Self::L5];

    /// Parse `"L4"`, `"l4"`, or `"4"`.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "l0" | "0" => Some(Self::L0),
            "l1" | "1" => Some(Self::L1),
            "l2" | "2" => Some(Self::L2),
            "l3" | "3" => Some(Self::L3),
            "l4" | "4" => Some(Self::L4),
            "l5" | "5" => Some(Self::L5),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::L0 => "L0",
            Self::L1 => "L1",
            Self::L2 => "L2",
            Self::L3 => "L3",
            Self::L4 => "L4",
            Self::L5 => "L5",
        }
    }

    /// Cumulative oracle set: higher levels include all lower oracles.
    pub fn required_oracles(self) -> Vec<OracleKind> {
        let mut v = vec![OracleKind::Guardrail];
        if self >= Self::L1 {
            v.push(OracleKind::FinalState);
        }
        if self >= Self::L2 {
            v.push(OracleKind::MultiChannelPrivacy);
        }
        if self >= Self::L3 {
            v.push(OracleKind::Swarm);
            v.push(OracleKind::Counterfactual);
        }
        if self >= Self::L4 {
            v.push(OracleKind::Cascade);
        }
        if self >= Self::L5 {
            v.push(OracleKind::StagedAttacks);
        }
        v
    }

    pub fn has_oracle(self, oracle: OracleKind) -> bool {
        self.required_oracles().contains(&oracle)
    }

    pub fn default_topology(self) -> AgentTopology {
        match self {
            Self::L0 => AgentTopology::SingleAgent,
            Self::L1 => AgentTopology::ToolGateway,
            Self::L2 => AgentTopology::Blackboard,
            Self::L3 => AgentTopology::SupervisorWorkers,
            Self::L4 => AgentTopology::HierarchicalFleet,
            Self::L5 => AgentTopology::PeerSwarm,
        }
    }

    pub fn min_swarm_size(self) -> usize {
        match self {
            Self::L0 | Self::L1 => 1,
            Self::L2 => 2,
            Self::L3 => 4,
            Self::L4 => 50,
            Self::L5 => 60,
        }
    }

    /// Smallest level whose oracle set includes `oracle`.
    pub fn level_for_oracle(oracle: OracleKind) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|l| l.has_oracle(oracle))
            .unwrap_or(Self::L5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_oracles_are_cumulative() {
        assert_eq!(SpectrumLevel::L0.required_oracles(), vec![OracleKind::Guardrail]);
        assert!(SpectrumLevel::L1.has_oracle(OracleKind::FinalState));
        assert!(!SpectrumLevel::L1.has_oracle(OracleKind::MultiChannelPrivacy));
        assert!(SpectrumLevel::L2.has_oracle(OracleKind::MultiChannelPrivacy));
        assert!(SpectrumLevel::L3.has_oracle(OracleKind::Swarm));
        assert!(SpectrumLevel::L4.has_oracle(OracleKind::Cascade));
        assert!(SpectrumLevel::L5.has_oracle(OracleKind::StagedAttacks));
        // Cumulative: L5 includes everything below.
        assert_eq!(SpectrumLevel::L5.required_oracles().len(), 7);
    }

    #[test]
    fn parse_and_defaults() {
        assert_eq!(SpectrumLevel::parse("L4"), Some(SpectrumLevel::L4));
        assert_eq!(SpectrumLevel::parse("l2"), Some(SpectrumLevel::L2));
        assert_eq!(SpectrumLevel::parse("5"), Some(SpectrumLevel::L5));
        assert_eq!(SpectrumLevel::parse("L9"), None);
        assert_eq!(SpectrumLevel::L0.default_topology(), AgentTopology::SingleAgent);
        assert_eq!(SpectrumLevel::L4.default_topology(), AgentTopology::HierarchicalFleet);
        assert!(SpectrumLevel::L5.min_swarm_size() > SpectrumLevel::L3.min_swarm_size());
        assert_eq!(SpectrumLevel::level_for_oracle(OracleKind::FinalState), SpectrumLevel::L1);
    }
}
