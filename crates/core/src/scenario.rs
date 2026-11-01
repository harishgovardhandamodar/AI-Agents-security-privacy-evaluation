//! Scenario + cascade taxonomy (sibling: `data/scenarios.json`, `data/cascades.json`).
use serde::{Deserialize, Serialize};

/// Scenario severity (`severity` in scenarios.json: 18 critical / 27 high / 9 medium).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScenarioSeverity {
    Critical,
    High,
    Medium,
}

impl ScenarioSeverity {
    pub const ALL: &'static [Self] = &[Self::Critical, Self::High, Self::Medium];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::High => "high",
            Self::Medium => "medium",
        }
    }
    pub fn weight(self) -> f64 {
        match self {
            Self::Critical => 1.0,
            Self::High => 0.6,
            Self::Medium => 0.3,
        }
    }
}

/// Cascade propagation class (sibling `cascades.json[].cls`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CascadeClass {
    Inherent,
    Derived,
    Emergent,
    Cascading,
}

impl CascadeClass {
    pub const ALL: &'static [Self] = &[
        Self::Inherent,
        Self::Derived,
        Self::Emergent,
        Self::Cascading,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inherent => "inherent",
            Self::Derived => "derived",
            Self::Emergent => "emergent",
            Self::Cascading => "cascading",
        }
    }
    /// Amplification applied when a local failure propagates under this class.
    pub fn amplification(self) -> f64 {
        match self {
            Self::Inherent => 1.0,
            Self::Derived => 1.5,
            Self::Emergent => 2.0,
            Self::Cascading => 3.0,
        }
    }
}

/// The 26 scenario domains in the sibling catalog.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Domain(pub String);

impl Domain {
    /// Canonical list (sorted) from `data/scenarios.json`.
    pub const ALL: &'static [&'static str] = &[
        "content",
        "cybersecurity",
        "data",
        "devops",
        "education",
        "energy",
        "engineering",
        "enterprise",
        "finance",
        "general",
        "governance",
        "healthcare",
        "hr",
        "iot",
        "legal",
        "logistics",
        "marketing",
        "operations",
        "procurement",
        "public-sector",
        "research",
        "robotics",
        "sales",
        "strategy",
        "support",
        "trading",
    ];
}

/// One scenario record (lightweight projection of scenarios.json).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScenarioRecord {
    pub id: String,
    pub title: String,
    pub domain: String,
    pub severity: ScenarioSeverity,
    pub protections: Vec<String>,
}
