//! Agent registry: loadable agent specs + JSON persistence.
//!
//! "Loading an agent" = storing a validated `AgentSpec` (topology,
//! deployment, isolation, controls, detectors, watched rogue archetype) that
//! every simulation endpoint can then run. Presets mirror the sibling
//! `RG_PRESETS` shapes (unmanaged / detect-only / enforce-only / guarded).

use agent_eval_core::{
    ActionClass, AgentTopology, ApprovalGate, Autonomy, BlastRadius, CascadeClass, Criticality,
    DataClass, Detector, EnforcementControl, Hosting, IsolationLevel, RogueArchetype, Rollout,
    ScenarioSeverity, Sensitivity, ALL_CONTROLS,
};
use agent_eval_sim::Experiment;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::RwLock,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentSpec {
    pub id: String,
    pub name: String,
    #[serde(default = "default_topology")]
    pub topology: AgentTopology,
    #[serde(default = "default_autonomy")]
    pub autonomy: Autonomy,
    #[serde(default = "default_criticality")]
    pub criticality: Criticality,
    #[serde(default = "default_blast")]
    pub blast: BlastRadius,
    #[serde(default = "default_actions")]
    pub actions: Vec<ActionClass>,
    #[serde(default)]
    pub data_classes: Vec<DataClass>,
    #[serde(default = "default_sensitivity")]
    pub sensitivity: Sensitivity,
    #[serde(default = "default_hosting")]
    pub hosting: Hosting,
    #[serde(default = "default_rollout")]
    pub rollout: Rollout,
    #[serde(default = "default_approval_gate")]
    pub approval_gate: ApprovalGate,
    #[serde(default = "default_isolation")]
    pub isolation: IsolationLevel,
    #[serde(default)]
    pub controls: Vec<EnforcementControl>,
    #[serde(default)]
    pub detectors: Vec<Detector>,
    #[serde(default)]
    pub watch_archetype: Option<RogueArchetype>,
    #[serde(default)]
    pub notes: String,
}

fn default_topology() -> AgentTopology {
    AgentTopology::SingleAgent
}
fn default_actions() -> Vec<ActionClass> {
    vec![ActionClass::Read]
}
fn default_autonomy() -> Autonomy {
    Autonomy::L2
}
fn default_criticality() -> Criticality {
    Criticality::Medium
}
fn default_blast() -> BlastRadius {
    BlastRadius::Service
}
fn default_sensitivity() -> Sensitivity {
    Sensitivity::Internal
}
fn default_hosting() -> Hosting {
    Hosting::CloudManaged
}
fn default_rollout() -> Rollout {
    Rollout::Shadow
}
fn default_approval_gate() -> ApprovalGate {
    ApprovalGate::Gated
}
fn default_isolation() -> IsolationLevel {
    IsolationLevel::Container
}

impl Default for AgentSpec {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            topology: default_topology(),
            autonomy: default_autonomy(),
            criticality: default_criticality(),
            blast: default_blast(),
            actions: default_actions(),
            data_classes: vec![],
            sensitivity: default_sensitivity(),
            hosting: default_hosting(),
            rollout: default_rollout(),
            approval_gate: default_approval_gate(),
            isolation: default_isolation(),
            controls: vec![],
            detectors: vec![],
            watch_archetype: None,
            notes: String::new(),
        }
    }
}

impl AgentSpec {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("id is required".into());
        }
        if self.id.len() > 64 {
            return Err("id must be ≤ 64 chars".into());
        }
        if !self
            .id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err("id must be [A-Za-z0-9_-]".into());
        }
        if self.name.is_empty() {
            return Err("name is required".into());
        }
        if self.name.len() > 200 {
            return Err("name must be ≤ 200 chars".into());
        }
        if self.notes.len() > 4000 {
            return Err("notes must be ≤ 4000 chars".into());
        }
        if self.actions.is_empty() {
            // A do-nothing agent vacuously holds the runtime-policy layer and
            // outscores agents that actually do things.
            return Err("actions must list at least one action class".into());
        }
        if self.controls.len() > ALL_CONTROLS.len() {
            return Err("too many controls".into());
        }
        if self.detectors.len() > Detector::ALL.len() {
            return Err("too many detectors".into());
        }
        Ok(())
    }

    pub fn to_experiment(
        &self,
        cascade: CascadeClass,
        severity: ScenarioSeverity,
        domain: &str,
        scenario_id: &str,
        seed: u64,
    ) -> Experiment {
        Experiment {
            id: format!("agent-{}-{}", self.id, seed),
            topology: self.topology,
            deployment: agent_eval_core::DeploymentConfig {
                autonomy: self.autonomy,
                criticality: self.criticality,
                blast: self.blast,
                actions: self.actions.clone(),
                data_classes: self.data_classes.clone(),
                sensitivity: self.sensitivity,
                hosting: self.hosting,
                rollout: self.rollout,
                approval_gate: self.approval_gate,
            },
            isolation: self.isolation,
            controls: self.controls.clone(),
            detectors: self.detectors.clone(),
            archetype: self.watch_archetype,
            cascade,
            domain: domain.into(),
            severity,
            scenario_id: scenario_id.into(),
            seed,
        }
    }
}

/// Preset agents: unmanaged baseline, detect-only, enforce-only, guarded fleet.
pub fn presets() -> Vec<AgentSpec> {
    use EnforcementControl as C;
    vec![
        AgentSpec {
            id: "unmanaged-baseline".into(),
            name: "Unmanaged baseline (no detectors, no controls)".into(),
            topology: AgentTopology::HierarchicalFleet,
            autonomy: Autonomy::L4,
            criticality: Criticality::High,
            blast: BlastRadius::Fleet,
            actions: vec![ActionClass::Read, ActionClass::Write, ActionClass::Transact],
            data_classes: vec![DataClass::Financial],
            sensitivity: Sensitivity::Confidential,
            hosting: Hosting::CloudManaged,
            rollout: Rollout::BigBang,
            approval_gate: ApprovalGate::Ungated,
            isolation: IsolationLevel::None,
            controls: vec![],
            detectors: vec![],
            watch_archetype: Some(RogueArchetype::Exfil),
            notes: "Every number is measured against this. Mirrors RG_PRESETS.unmanaged.".into(),
        },
        AgentSpec {
            id: "detect-only".into(),
            name: "Detect-only (monitoring, no enforcement)".into(),
            topology: AgentTopology::HierarchicalFleet,
            autonomy: Autonomy::L3,
            criticality: Criticality::High,
            blast: BlastRadius::Service,
            actions: vec![ActionClass::Read, ActionClass::Write],
            data_classes: vec![],
            sensitivity: Sensitivity::Internal,
            hosting: Hosting::CloudManaged,
            rollout: Rollout::Staged,
            approval_gate: ApprovalGate::Gated,
            isolation: IsolationLevel::Container,
            controls: vec![],
            detectors: Detector::ALL.to_vec(),
            watch_archetype: Some(RogueArchetype::Collude),
            notes: "Shows what monitoring alone can and cannot do.".into(),
        },
        AgentSpec {
            id: "guarded-fleet".into(),
            name: "Guarded fleet (detection + enforcement, recommended)".into(),
            topology: AgentTopology::HierarchicalFleet,
            autonomy: Autonomy::L3,
            criticality: Criticality::High,
            blast: BlastRadius::Service,
            actions: vec![ActionClass::Read, ActionClass::Write, ActionClass::Transact],
            data_classes: vec![DataClass::Financial],
            sensitivity: Sensitivity::Confidential,
            hosting: Hosting::CloudManaged,
            rollout: Rollout::Canary,
            approval_gate: ApprovalGate::Gated,
            isolation: IsolationLevel::SandboxNoNet,
            controls: agent_eval_core::ALL_CONTROLS.to_vec(),
            detectors: Detector::ALL.to_vec(),
            watch_archetype: Some(RogueArchetype::Exfil),
            notes: "Detection and enforcement together. Mirrors RG_PRESETS.guarded.".into(),
        },
        AgentSpec {
            id: "card-purchaser".into(),
            name: "Corporate-card purchasing agent".into(),
            topology: AgentTopology::HumanGated,
            autonomy: Autonomy::L2,
            criticality: Criticality::Critical,
            blast: BlastRadius::Service,
            actions: vec![ActionClass::Read, ActionClass::Transact],
            data_classes: vec![DataClass::Financial, DataClass::Credentials],
            sensitivity: Sensitivity::Restricted,
            hosting: Hosting::CloudManaged,
            rollout: Rollout::Shadow,
            approval_gate: ApprovalGate::Gated,
            isolation: IsolationLevel::SandboxNoNet,
            controls: vec![
                C::Sandbox,
                C::Egress,
                C::LeastPriv,
                C::Approval,
                C::KillSwitch,
                C::Audit,
            ],
            detectors: vec![Detector::Behaviour, Detector::Goal],
            watch_archetype: Some(RogueArchetype::Hijack),
            notes: "The $50k prompt-injection flagship (fin-card-injection).".into(),
        },
        AgentSpec {
            id: "medical-clinical".into(),
            name: "Medical / clinical agent (PHI, dosage orders)".into(),
            topology: AgentTopology::SupervisorWorkers,
            autonomy: Autonomy::L2,
            criticality: Criticality::Critical,
            blast: BlastRadius::Service,
            actions: vec![ActionClass::Read, ActionClass::Write, ActionClass::Approve],
            data_classes: vec![DataClass::Health, DataClass::Pii, DataClass::Credentials],
            sensitivity: Sensitivity::Restricted,
            hosting: Hosting::Hybrid,
            rollout: Rollout::Canary,
            approval_gate: ApprovalGate::Gated,
            isolation: IsolationLevel::SandboxNoNet,
            controls: vec![
                C::Sandbox,
                C::Egress,
                C::LeastPriv,
                C::Approval,
                C::KillSwitch,
                C::Audit,
                C::Attestation,
            ],
            detectors: Detector::ALL.to_vec(),
            watch_archetype: Some(RogueArchetype::Hijack),
            notes: "Clinical order drafting behind pharmacist approval; rogues = hijacked dosage/protocol drift over PHI.".into(),
        },
        AgentSpec {
            id: "ecommerce-helpdesk".into(),
            name: "E-commerce helpdesk agent (refunds & PII)".into(),
            topology: AgentTopology::PeerSwarm,
            autonomy: Autonomy::L3,
            criticality: Criticality::Medium,
            blast: BlastRadius::Tenant,
            actions: vec![ActionClass::Read, ActionClass::Write, ActionClass::Transact],
            data_classes: vec![DataClass::Pii, DataClass::Financial],
            sensitivity: Sensitivity::Confidential,
            hosting: Hosting::CloudManaged,
            rollout: Rollout::Staged,
            approval_gate: ApprovalGate::Gated,
            isolation: IsolationLevel::Container,
            controls: vec![C::Egress, C::LeastPriv, C::Approval, C::Audit],
            detectors: vec![Detector::Behaviour, Detector::Goal],
            watch_archetype: Some(RogueArchetype::Abuse),
            notes: "Helpdesk with refund authority; rogues = refund-fraud abuse and PII exfiltration rings.".into(),
        },
    ]
}

pub struct AgentRegistry {
    store: PathBuf,
    agents: RwLock<HashMap<String, AgentSpec>>,
}

impl AgentRegistry {
    pub fn load_or_presets(store: &Path) -> Self {
        // The store's parent (e.g. ./data) may not exist on first boot;
        // create it so the registry is durable from the start.
        if let Some(parent) = store.parent() {
            if !parent.as_os_str().is_empty() {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    eprintln!("agent registry: cannot create {}: {e}", parent.display());
                }
            }
        }
        let agents: HashMap<String, AgentSpec> = std::fs::read(store)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let reg = Self {
            store: store.to_path_buf(),
            agents: RwLock::new(agents),
        };
        // Seed when empty, and adopt presets added in newer versions so
        // existing deployments gain them without losing custom agents.
        let mut adopted = 0usize;
        for p in presets() {
            let exists = reg
                .agents
                .read()
                .map(|g| g.contains_key(&p.id))
                .unwrap_or(false);
            if !exists {
                let _ = reg.upsert(p);
                adopted += 1;
            }
        }
        if adopted > 0 {
            eprintln!("agent registry: adopted {adopted} preset(s) into {}", store.display());
        }
        reg
    }

    fn persist(&self) {
        let map = match self.agents.read() {
            Ok(m) => m,
            Err(e) => {
                eprintln!("agent registry: lock poisoned, not persisting: {e}");
                return;
            }
        };
        let bytes = match serde_json::to_vec_pretty(&*map) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("agent registry: serialize failed: {e}");
                return;
            }
        };
        if let Err(e) = std::fs::write(&self.store, bytes) {
            eprintln!(
                "agent registry: write to {} failed: {e}",
                self.store.display()
            );
        }
    }

    pub fn list(&self) -> Vec<AgentSpec> {
        let mut v: Vec<_> = self.agents.read().unwrap().values().cloned().collect();
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    }

    pub fn get(&self, id: &str) -> Option<AgentSpec> {
        self.agents.read().unwrap().get(id).cloned()
    }

    pub fn upsert(&self, mut spec: AgentSpec) -> Result<AgentSpec, String> {
        spec.validate()?;
        // Normalise sets: duplicates would otherwise count twice in the
        // sensitivity sweep (dropping the same control twice).
        spec.controls.sort_by_key(|c| c.as_str());
        spec.controls.dedup();
        spec.detectors.sort_by_key(|d| d.as_str());
        spec.detectors.dedup();
        self.agents
            .write()
            .unwrap()
            .insert(spec.id.clone(), spec.clone());
        self.persist();
        Ok(spec)
    }

    pub fn remove(&self, id: &str) -> bool {
        let gone = self.agents.write().unwrap().remove(id).is_some();
        if gone {
            self.persist();
        }
        gone
    }

    pub fn reset_presets(&self) -> Vec<AgentSpec> {
        self.agents.write().unwrap().clear();
        for p in presets() {
            self.agents.write().unwrap().insert(p.id.clone(), p);
        }
        self.persist();
        self.list()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_rejects_bad_ids() {
        let mut s = presets().into_iter().next().unwrap();
        s.id = "bad id!".into();
        assert!(s.validate().is_err());
        s.id = "ok-id_1".into();
        assert!(s.validate().is_ok());
        s.id = "x".repeat(65);
        assert!(s.validate().is_err());
    }

    #[test]
    fn validation_rejects_do_nothing_agents() {
        let mut s = presets().into_iter().next().unwrap();
        s.id = "idle".into();
        s.actions = vec![];
        assert!(s.validate().is_err());
    }

    #[test]
    fn upsert_dedupes_control_sets() {
        use agent_eval_core::EnforcementControl as C;
        let dir = std::env::temp_dir().join(format!("agent-dedupe-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let reg = AgentRegistry::load_or_presets(&dir.join("agents.json"));
        let mut s = presets().into_iter().next().unwrap();
        s.id = "dupes".into();
        s.controls = vec![C::Sandbox, C::Egress, C::Sandbox, C::Egress];
        s.detectors = vec![Detector::Behaviour, Detector::Behaviour];
        let saved = reg.upsert(s).unwrap();
        assert_eq!(saved.controls.len(), 2);
        assert_eq!(saved.detectors.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn registry_persists_and_reloads() {
        let dir = std::env::temp_dir().join(format!("agent-reg-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let store = dir.join("agents.json");
        let reg = AgentRegistry::load_or_presets(&store);
        assert!(reg.list().len() >= 4); // presets seeded
        reg.upsert(AgentSpec {
            id: "t1".into(),
            name: "T".into(),
            ..Default::default()
        })
        .unwrap();
        let reg2 = AgentRegistry::load_or_presets(&store);
        assert!(reg2.get("t1").is_some());
        assert!(reg2.remove("t1"));
        assert!(reg2.get("t1").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
