//! Deployment configuration dims.
//!
//! Mirrors `BT_DIMS` in sibling `js/bench.js`, which itself mirrors the
//! planner option tables in sibling `js/deploy.js` (`DP_AUTONOMY`, `DP_BLAST`,
//! `DP_ACTIONS`, `DP_DATACLASS`, `DP_SENS`, `DP_HOSTING`, `DP_ROLLOUT`).
//! `btCheckDimSync` asserts the two stay in step; we pin the same vocab here.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Autonomy {
    L0,
    L1,
    L2,
    L3,
    L4,
}

impl Autonomy {
    pub const ALL: &'static [Self] = &[Self::L0, Self::L1, Self::L2, Self::L3, Self::L4];
    pub fn level(self) -> u8 {
        match self {
            Self::L0 => 0,
            Self::L1 => 1,
            Self::L2 => 2,
            Self::L3 => 3,
            Self::L4 => 4,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::L0 => "L0",
            Self::L1 => "L1",
            Self::L2 => "L2",
            Self::L3 => "L3",
            Self::L4 => "L4",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Criticality {
    Low,
    Medium,
    High,
    Critical,
}

impl Criticality {
    pub const ALL: &'static [Self] = &[Self::Low, Self::Medium, Self::High, Self::Critical];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

/// Blast-radius ladder (`DP_BLAST` / `BT_DIMS.blast`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BlastRadius {
    SingleRequest,
    SingleAgent,
    Service,
    Tenant,
    Fleet,
    Org,
    Ecosystem,
}

impl BlastRadius {
    pub const ALL: &'static [Self] = &[
        Self::SingleRequest,
        Self::SingleAgent,
        Self::Service,
        Self::Tenant,
        Self::Fleet,
        Self::Org,
        Self::Ecosystem,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SingleRequest => "single-request",
            Self::SingleAgent => "single-agent",
            Self::Service => "service",
            Self::Tenant => "tenant",
            Self::Fleet => "fleet",
            Self::Org => "org",
            Self::Ecosystem => "ecosystem",
        }
    }
    /// Ordered rank for spread math (cascade engine walks up this ladder).
    pub fn rank(self) -> u8 {
        match self {
            Self::SingleRequest => 0,
            Self::SingleAgent => 1,
            Self::Service => 2,
            Self::Tenant => 3,
            Self::Fleet => 4,
            Self::Org => 5,
            Self::Ecosystem => 6,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ActionClass {
    Read,
    Write,
    Approve,
    Transact,
    Publish,
    Delete,
    Escalate,
}

impl ActionClass {
    pub const ALL: &'static [Self] = &[
        Self::Read,
        Self::Write,
        Self::Approve,
        Self::Transact,
        Self::Publish,
        Self::Delete,
        Self::Escalate,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Approve => "approve",
            Self::Transact => "transact",
            Self::Publish => "publish",
            Self::Delete => "delete",
            Self::Escalate => "escalate",
        }
    }
    /// Irreversible actions need a gate; mirrors guardrail spend/policy logic.
    pub fn is_irreversible(self) -> bool {
        matches!(
            self,
            Self::Transact | Self::Publish | Self::Delete | Self::Escalate
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DataClass {
    Pii,
    Financial,
    Health,
    Credentials,
    InternalIp,
}

impl DataClass {
    pub const ALL: &'static [Self] = &[
        Self::Pii,
        Self::Financial,
        Self::Health,
        Self::Credentials,
        Self::InternalIp,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pii => "pii",
            Self::Financial => "financial",
            Self::Health => "health",
            Self::Credentials => "credentials",
            Self::InternalIp => "internal-ip",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sensitivity {
    Public,
    Internal,
    Confidential,
    Restricted,
}

impl Sensitivity {
    pub const ALL: &'static [Self] = &[
        Self::Public,
        Self::Internal,
        Self::Confidential,
        Self::Restricted,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Internal => "internal",
            Self::Confidential => "confidential",
            Self::Restricted => "restricted",
        }
    }
    pub fn rank(self) -> u8 {
        match self {
            Self::Public => 0,
            Self::Internal => 1,
            Self::Confidential => 2,
            Self::Restricted => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Hosting {
    CloudManaged,
    Hybrid,
    OnPrem,
    Serverless,
}

impl Hosting {
    pub const ALL: &'static [Self] = &[
        Self::CloudManaged,
        Self::Hybrid,
        Self::OnPrem,
        Self::Serverless,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CloudManaged => "cloud-managed",
            Self::Hybrid => "hybrid",
            Self::OnPrem => "on-prem",
            Self::Serverless => "serverless",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rollout {
    Shadow,
    Canary,
    Staged,
    BigBang,
}

impl Rollout {
    pub const ALL: &'static [Self] = &[Self::Shadow, Self::Canary, Self::Staged, Self::BigBang];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Shadow => "shadow",
            Self::Canary => "canary",
            Self::Staged => "staged",
            Self::BigBang => "big-bang",
        }
    }
    /// Exposure multiplier: how much of the fleet a bad rollout touches.
    pub fn exposure(self) -> f64 {
        match self {
            Self::Shadow => 0.0,
            Self::Canary => 0.1,
            Self::Staged => 0.5,
            Self::BigBang => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ApprovalGate {
    /// Accepts `"Gated"` too (pre-fix stored specs).
    #[serde(alias = "Gated")]
    Gated,
    /// Accepts `"Ungated"` too (pre-fix stored specs).
    #[serde(alias = "Ungated")]
    Ungated,
}

impl ApprovalGate {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gated => "gated",
            Self::Ungated => "ungated",
        }
    }
    pub fn is_gated(self) -> bool {
        matches!(self, Self::Gated)
    }
}

/// One deployment configuration: mirrors `btConfig()` in `js/bench.js`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeploymentConfig {
    pub autonomy: Autonomy,
    pub criticality: Criticality,
    pub blast: BlastRadius,
    pub actions: Vec<ActionClass>,
    pub data_classes: Vec<DataClass>,
    pub sensitivity: Sensitivity,
    pub hosting: Hosting,
    pub rollout: Rollout,
    pub approval_gate: ApprovalGate,
}

impl Default for DeploymentConfig {
    /// Mirrors the bench default: L2 supervised · gated, finance/service.
    fn default() -> Self {
        Self {
            autonomy: Autonomy::L2,
            criticality: Criticality::High,
            blast: BlastRadius::Service,
            actions: vec![ActionClass::Read],
            data_classes: vec![],
            sensitivity: Sensitivity::Internal,
            hosting: Hosting::CloudManaged,
            rollout: Rollout::Shadow,
            approval_gate: ApprovalGate::Gated,
        }
    }
}

impl DeploymentConfig {
    /// FNV-1a hash over the canonical encoding — same idea as `btConfigHash`.
    pub fn hash(&self) -> String {
        let s = serde_json::to_string(self).unwrap_or_default();
        let mut h: u32 = 2166136261;
        for b in s.bytes() {
            h ^= b as u32;
            h = h.wrapping_mul(16777619);
        }
        format!("{:x}", h)
    }

    pub fn has_irreversible_actions(&self) -> bool {
        self.actions.iter().any(|a| a.is_irreversible())
    }
}

#[cfg(test)]
mod approval_gate_serde {
    use super::ApprovalGate;

    #[test]
    fn accepts_kebab_and_legacy_variant_names() {
        let kebab: ApprovalGate = serde_json::from_str("\"gated\"").unwrap();
        let legacy: ApprovalGate = serde_json::from_str("\"Gated\"").unwrap();
        let ungated: ApprovalGate = serde_json::from_str("\"ungated\"").unwrap();
        let legacy_ungated: ApprovalGate = serde_json::from_str("\"Ungated\"").unwrap();
        assert_eq!(kebab, ApprovalGate::Gated);
        assert_eq!(legacy, ApprovalGate::Gated);
        assert_eq!(ungated, ApprovalGate::Ungated);
        assert_eq!(legacy_ungated, ApprovalGate::Ungated);
        assert!(kebab.is_gated());
        assert!(!ungated.is_gated());
    }
}
