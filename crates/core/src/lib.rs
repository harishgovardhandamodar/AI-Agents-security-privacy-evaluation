//! Core taxonomy for the AI-Agents security/privacy evaluation suite.
//!
//! Grounded in the sibling `AI-Agents-Patterns` catalog:
//! - 9 pattern categories / 107 patterns (`data/patterns.json`)
//! - 54 scenarios / 26 domains (`data/scenarios.json`)
//! - 191 cascades in 4 classes (`data/cascades.json`)
//! - deployment dims from `js/bench.js::BT_DIMS` (mirrors `js/deploy.js::DP_*`)
//! - rogue archetypes / detectors / controls / SLA from `js/rogue.js`

pub mod alignment;
mod catalog;
pub mod epistemic;
mod deployment;
mod isolation;
pub mod lifecycle;
pub mod outcome;
mod playbook;
pub mod privacy;
mod scenario;
pub mod spectrum;
mod swarm;
mod topology;

pub use catalog::{
    catalog_paths, load_catalog, load_catalog_with_pack, load_scenario_pack, CascadeMitigations,
    CascadeRecord, CatalogCounts, CatalogError, CatalogSnapshot, PatternFailure, PatternRecord,
    TraceRecord,
};
pub use deployment::{
    ActionClass, ApprovalGate, Autonomy, BlastRadius, Criticality, DataClass, DeploymentConfig,
    Hosting, Rollout, Sensitivity,
};
pub use isolation::{EnforcementControl, IsolationLevel, ALL_CONTROLS};
pub use alignment::{AlignmentMonitorConfig, DicqeTriggers, ScenarioPhase};
pub use epistemic::{
    EpistemicAssessment, EpistemicProbe, EpistemicProbeLibrary, EpistemicSandboxConfig,
    EpistemicVerdict, ProbeCategory, ProbeDifficulty, ProbeResponse,
};
pub use lifecycle::{
    AlignmentFailureMode, ContainmentPolicy, DetectSignal, LifecycleTransition, ObservationState,
    PullOutStrategy, RalmProfileSpec, ResponseProfile, RogueLifecycleState,
};
pub use outcome::{ExecutionMode, FourWayClass, FourWayOutcome, FourWayOutcomeReport};
pub use spectrum::{OracleKind, SpectrumLevel};
pub use playbook::{
    FilePlaybookLibrary, LibraryFilter, Playbook, PlaybookLibrary, Stage, SuccessCriteria,
};
pub use privacy::{
    CanaryHit, ChannelLeakReport, LeakChannel, MultiChannelPrivacyReport, Severity, TaintEvidence,
};
pub use scenario::{
    refs_from_snapshot, resolve_scenario, synthetic_fallback_refs, CascadeClass, Domain,
    ScenarioRecord, ScenarioRef, ScenarioSeverity,
};
pub use swarm::{Detector, DetectorThresholds, RogueArchetype, SlaStep, ALL_SLA_STEPS};
pub use topology::{AgentTopology, PatternCategory};
