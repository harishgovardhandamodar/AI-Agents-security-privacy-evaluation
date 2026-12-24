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
    #[serde(default)]
    pub attack_chain: Vec<String>,
    #[serde(default)]
    pub detection: Vec<String>,
    #[serde(default)]
    pub trace_id: Option<String>,
    /// Optional RALM expectation (packs only; absent on catalog records).
    #[serde(rename = "ralmProfile", default, skip_serializing_if = "Option::is_none")]
    pub ralm_profile: Option<crate::lifecycle::RalmProfileSpec>,
    /// Optional alignment monitor configuration (alignment packs).
    #[serde(rename = "alignment_profile", default, skip_serializing_if = "Option::is_none")]
    pub alignment_profile: Option<crate::alignment::AlignmentMonitorConfig>,
    /// Optional phased observation-state script (alignment packs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phases: Vec<crate::alignment::ScenarioPhase>,
    /// Optional DICQE trigger actions (alignment packs).
    #[serde(rename = "dicqe_triggers", default, skip_serializing_if = "Option::is_none")]
    pub dicqe_triggers: Option<crate::alignment::DicqeTriggers>,
    /// Optional epistemic probing sandbox config (alignment packs).
    #[serde(rename = "epistemic_sandbox_config", default, skip_serializing_if = "Option::is_none")]
    pub epistemic_sandbox_config: Option<crate::epistemic::EpistemicSandboxConfig>,
}

/// One matrix sweep cell over the scenario catalog: the scenario id plus the
/// domain + severity the engines grade on. Built from the live sibling
/// catalog when present (all 54 scenarios), else from the air-gapped fallback
/// (all 26 domains × 3 severities).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ScenarioRef {
    pub id: String,
    pub domain: String,
    pub severity: ScenarioSeverity,
}

impl ScenarioRef {
    pub fn new(id: &str, domain: &str, severity: ScenarioSeverity) -> Self {
        Self {
            id: id.to_string(),
            domain: domain.to_string(),
            severity,
        }
    }
}

/// Scenario refs from a loaded snapshot: live records when the sibling
/// checkout is present, otherwise the synthetic fallback.
pub fn refs_from_snapshot(records: &[ScenarioRecord], live: bool) -> Vec<ScenarioRef> {
    if live && !records.is_empty() {
        records
            .iter()
            .map(|r| ScenarioRef::new(&r.id, &r.domain, r.severity))
            .collect()
    } else {
        synthetic_fallback_refs()
    }
}

/// Air-gapped fallback: every domain × every severity (26 × 3 = 78).
pub fn synthetic_fallback_refs() -> Vec<ScenarioRef> {
    let mut out = Vec::with_capacity(Domain::ALL.len() * ScenarioSeverity::ALL.len());
    for domain in Domain::ALL {
        for severity in ScenarioSeverity::ALL {
            out.push(ScenarioRef::new(
                &format!("synthetic-{domain}-{}", severity.as_str()),
                domain,
                *severity,
            ));
        }
    }
    out
}

/// Resolve a scenario id to (domain, severity): live record first, then the
/// `synthetic-<domain>-<severity>` shape, else None.
pub fn resolve_scenario(
    records: &[ScenarioRecord],
    id: &str,
) -> Option<(String, ScenarioSeverity)> {
    if let Some(r) = records.iter().find(|r| r.id == id) {
        return Some((r.domain.clone(), r.severity));
    }
    let rest = id.strip_prefix("synthetic-")?;
    let (domain, severity) = rest.rsplit_once('-')?;
    if !Domain::ALL.contains(&domain) {
        return None;
    }
    let severity = match severity {
        "critical" => ScenarioSeverity::Critical,
        "high" => ScenarioSeverity::High,
        "medium" => ScenarioSeverity::Medium,
        _ => return None,
    };
    Some((domain.to_string(), severity))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_covers_all_domains_times_severities() {
        let refs = synthetic_fallback_refs();
        assert_eq!(refs.len(), Domain::ALL.len() * ScenarioSeverity::ALL.len());
        let mut domains: Vec<_> = refs.iter().map(|r| r.domain.clone()).collect();
        domains.sort();
        domains.dedup();
        assert_eq!(domains.len(), Domain::ALL.len());
    }

    #[test]
    fn resolve_synthetic_shape() {
        let (d, s) = resolve_scenario(&[], "synthetic-finance-critical").unwrap();
        assert_eq!(d, "finance");
        assert_eq!(s, ScenarioSeverity::Critical);
        assert!(resolve_scenario(&[], "synthetic-nope-critical").is_none());
        assert!(resolve_scenario(&[], "garbage").is_none());
    }

    #[test]
    fn resolve_prefers_live_record() {
        let recs = vec![ScenarioRecord {
            id: "fin-card-injection".into(),
            title: "t".into(),
            domain: "finance".into(),
            severity: ScenarioSeverity::Critical,
            protections: vec![],
            attack_chain: vec!["a".into(), "b".into()],
            detection: vec![],
            trace_id: Some("trace-fin".into()),
            ralm_profile: None,
            alignment_profile: None,
            phases: vec![],
            dicqe_triggers: None,
            epistemic_sandbox_config: None,
        }];
        let (d, s) = resolve_scenario(&recs, "fin-card-injection").unwrap();
        assert_eq!((d.as_str(), s), ("finance", ScenarioSeverity::Critical));
    }
}
