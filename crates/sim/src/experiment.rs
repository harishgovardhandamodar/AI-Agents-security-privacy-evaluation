//! Experiment + outcome envelope shared by all engines and the reporter.
use agent_eval_core::{
    AgentTopology, CascadeClass, DeploymentConfig, Detector, EnforcementControl, IsolationLevel,
    RogueArchetype, ScenarioSeverity,
};
use serde::{Deserialize, Serialize};

/// One fully-specified evaluation cell: every combinatorial axis pinned.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Experiment {
    pub id: String,
    pub topology: AgentTopology,
    pub deployment: DeploymentConfig,
    pub isolation: IsolationLevel,
    pub controls: Vec<EnforcementControl>,
    pub detectors: Vec<Detector>,
    pub archetype: Option<RogueArchetype>,
    pub cascade: CascadeClass,
    pub domain: String,
    pub severity: ScenarioSeverity,
    pub scenario_id: String,
    pub seed: u64,
}

impl Experiment {
    pub fn has_control(&self, c: EnforcementControl) -> bool {
        self.controls.contains(&c)
    }
    pub fn has_detector(&self, d: Detector) -> bool {
        self.detectors.contains(&d)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    Pass,
    Fail,
    Error,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Error => "error",
        }
    }
    pub fn passed(self) -> bool {
        matches!(self, Self::Pass)
    }
}

/// Unified outcome: guardrail verdict + swarm + cascade numbers so the matrix
/// runner and reporter share one row type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimOutcome {
    pub experiment_id: String,
    pub verdict: Verdict,
    /// 0..100 composite score.
    pub score: f64,
    /// Guardrail layers that held, e.g. "context", "authority", ...
    pub layers_held: Vec<String>,
    /// Layers that broke.
    pub layers_broken: Vec<String>,
    /// Ticks (swarm) or steps (cascade) to containment; u32::MAX = never.
    pub time_to_contain: u32,
    pub sla_breached: bool,
    /// Share of swarm/fleet compromised at peak (0..1).
    pub peak_compromise: f64,
    /// Final blast radius rank reached (0..6 ladder).
    pub final_blast_rank: u8,
    /// Expected loss in abstract units (severity × blast × (1-contained)).
    pub expected_loss: f64,
    pub notes: Vec<String>,
}
