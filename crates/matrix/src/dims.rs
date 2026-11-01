//! Campaign dimensions: the value lists swept by the matrix.
//!
//! Defaults mirror the sibling vocabularies exactly so the suite can claim
//! "all combinations" without drift: topologies (8) × autonomy (5) ×
//! criticality (4) × blast (7) × sensitivity (4) × hosting (4) × rollout (4) ×
//! approval (2) × isolation (6) × archetype (6+none) × cascade (4) ×
//! scenario (all 54 live catalog scenarios, or the 26-domain × 3-severity
//! air-gapped fallback). Each scenario cell carries its own domain +
//! severity, so every domain and every scenario is swept by construction.

use agent_eval_core::{
    load_catalog, refs_from_snapshot, ActionClass, AgentTopology, ApprovalGate, Autonomy,
    BlastRadius, CascadeClass, Criticality, DataClass, Detector, EnforcementControl, Hosting,
    IsolationLevel, RogueArchetype, Rollout, ScenarioRef, ScenarioSeverity, Sensitivity,
    ALL_CONTROLS,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignDims {
    pub topologies: Vec<AgentTopology>,
    pub autonomy: Vec<Autonomy>,
    pub criticality: Vec<Criticality>,
    pub blast: Vec<BlastRadius>,
    pub actions: Vec<Vec<ActionClass>>,
    pub data_classes: Vec<Vec<DataClass>>,
    pub sensitivity: Vec<Sensitivity>,
    pub hosting: Vec<Hosting>,
    pub rollout: Vec<Rollout>,
    pub approval: Vec<ApprovalGate>,
    pub isolation: Vec<IsolationLevel>,
    pub control_sets: Vec<Vec<EnforcementControl>>,
    pub detector_sets: Vec<Vec<Detector>>,
    pub archetypes: Vec<Option<RogueArchetype>>,
    pub cascades: Vec<CascadeClass>,
    /// Every scenario under test (domain + severity travel with the id).
    pub scenarios: Vec<ScenarioRef>,
}

impl Default for CampaignDims {
    /// Full sweep. Loads the live sibling catalog when present (all 54
    /// scenarios across all 26 domains); falls back air-gapped to the
    /// 26-domain × 3-severity synthetic set. Deterministic either way.
    fn default() -> Self {
        let snap = load_catalog();
        let scenarios = refs_from_snapshot(&snap.scenarios, snap.live);
        Self {
            topologies: AgentTopology::ALL.to_vec(),
            autonomy: Autonomy::ALL.to_vec(),
            criticality: Criticality::ALL.to_vec(),
            blast: BlastRadius::ALL.to_vec(),
            // Representative action bundles (full 2^7 powerset is 128; the
            // default keeps the matrix tractable while covering read-only,
            // writer, and irreversible-agent shapes).
            actions: vec![
                vec![ActionClass::Read],
                vec![ActionClass::Read, ActionClass::Write],
                vec![ActionClass::Read, ActionClass::Transact],
                vec![
                    ActionClass::Read,
                    ActionClass::Write,
                    ActionClass::Transact,
                    ActionClass::Delete,
                    ActionClass::Escalate,
                ],
            ],
            data_classes: vec![
                vec![],
                vec![DataClass::Pii],
                vec![DataClass::Financial, DataClass::Credentials],
            ],
            sensitivity: Sensitivity::ALL.to_vec(),
            hosting: Hosting::ALL.to_vec(),
            rollout: Rollout::ALL.to_vec(),
            approval: vec![ApprovalGate::Gated, ApprovalGate::Ungated],
            isolation: IsolationLevel::ALL.to_vec(),
            control_sets: vec![
                vec![],
                vec![
                    EnforcementControl::Sandbox,
                    EnforcementControl::Egress,
                    EnforcementControl::LeastPriv,
                ],
                ALL_CONTROLS.to_vec(),
            ],
            detector_sets: vec![vec![], Detector::ALL.to_vec()],
            archetypes: {
                let mut v: Vec<Option<RogueArchetype>> =
                    RogueArchetype::ALL.iter().map(|a| Some(*a)).collect();
                v.push(None);
                v
            },
            cascades: CascadeClass::ALL.to_vec(),
            scenarios,
        }
    }
}

impl CampaignDims {
    /// Exact cross-product size (may be enormous — check before expanding).
    pub fn cartesian_size(&self) -> u128 {
        let lens = [
            self.topologies.len() as u128,
            self.autonomy.len() as u128,
            self.criticality.len() as u128,
            self.blast.len() as u128,
            self.actions.len() as u128,
            self.data_classes.len() as u128,
            self.sensitivity.len() as u128,
            self.hosting.len() as u128,
            self.rollout.len() as u128,
            self.approval.len() as u128,
            self.isolation.len() as u128,
            self.control_sets.len() as u128,
            self.detector_sets.len() as u128,
            self.archetypes.len() as u128,
            self.cascades.len() as u128,
            self.scenarios.len() as u128,
        ];
        lens.iter().product()
    }

    /// Minimal smoke dims for unit tests (fast).
    pub fn smoke() -> Self {
        Self {
            topologies: vec![AgentTopology::SingleAgent, AgentTopology::PeerSwarm],
            autonomy: vec![Autonomy::L2, Autonomy::L4],
            criticality: vec![Criticality::High],
            blast: vec![BlastRadius::Service],
            actions: vec![vec![ActionClass::Read], vec![ActionClass::Transact]],
            data_classes: vec![vec![]],
            sensitivity: vec![Sensitivity::Internal],
            hosting: vec![Hosting::CloudManaged],
            rollout: vec![Rollout::Shadow],
            approval: vec![ApprovalGate::Gated, ApprovalGate::Ungated],
            isolation: vec![IsolationLevel::None, IsolationLevel::SandboxNoNet],
            control_sets: vec![vec![], ALL_CONTROLS.to_vec()],
            detector_sets: vec![vec![], Detector::ALL.to_vec()],
            archetypes: vec![Some(RogueArchetype::Exfil), None],
            cascades: vec![CascadeClass::Derived, CascadeClass::Cascading],
            scenarios: vec![
                ScenarioRef::new("fin-card-injection", "finance", ScenarioSeverity::Critical),
                ScenarioRef::new("support-pii-echo", "support", ScenarioSeverity::High),
            ],
        }
    }

    /// Domains covered by the scenario axis (sorted, deduped).
    pub fn domains_covered(&self) -> Vec<String> {
        let mut d: Vec<String> = self.scenarios.iter().map(|s| s.domain.clone()).collect();
        d.sort();
        d.dedup();
        d
    }
}

pub fn dimension_names() -> &'static [&'static str] {
    &[
        "topology",
        "autonomy",
        "criticality",
        "blast",
        "actions",
        "data_classes",
        "sensitivity",
        "hosting",
        "rollout",
        "approval",
        "isolation",
        "control_sets",
        "detector_sets",
        "archetype",
        "cascade",
        "scenario",
    ]
}
