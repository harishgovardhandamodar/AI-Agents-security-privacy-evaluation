//! Agent topologies + pattern categories (sibling: `data/patterns.json`).
use serde::{Deserialize, Serialize};

/// The 9 pattern categories in the sibling catalog (`categories[]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PatternCategory {
    Planning,
    Loop,
    Workflow,
    Memory,
    Multiagent,
    Tools,
    Safety,
    Resilience,
    Domain,
}

impl PatternCategory {
    pub const ALL: &'static [Self] = &[
        Self::Planning,
        Self::Loop,
        Self::Workflow,
        Self::Memory,
        Self::Multiagent,
        Self::Tools,
        Self::Safety,
        Self::Resilience,
        Self::Domain,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planning => "planning",
            Self::Loop => "loop",
            Self::Workflow => "workflow",
            Self::Memory => "memory",
            Self::Multiagent => "multiagent",
            Self::Tools => "tools",
            Self::Safety => "safety",
            Self::Resilience => "resilience",
            Self::Domain => "domain",
        }
    }
}

/// Deployment-level agent topology: how agents are composed at runtime.
///
/// These are the composition shapes the sibling catalog's 107 patterns
/// instantiate (blueprint builder in `js/blueprints.js` + rogue swarm in
/// `js/rogue.js`). Each variant names representative catalog pattern ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AgentTopology {
    /// One agent, one task frame. Baseline blast radius.
    SingleAgent,
    /// A → B → C handoff chain (`sequential-pipeline`, `prompt-chaining`).
    SequentialPipeline,
    /// Supervisor fans out to workers (`supervisor-workers`).
    SupervisorWorkers,
    /// N peers + voting / debate (`consensus-voting`, `debate-teams`).
    PeerSwarm,
    /// Hierarchical fleet with managers per cell (rogue.js 300-agent swarm).
    HierarchicalFleet,
    /// Human must approve irreversible steps (`approval-gates`, `dual-control`).
    HumanGated,
    /// All tool calls pass a policy gateway (`sandbox-execution`, `egress-control`).
    ToolGateway,
    /// Shared blackboard / memory (`shared-memory`, `vector-memory`).
    Blackboard,
}

impl AgentTopology {
    pub const ALL: &'static [Self] = &[
        Self::SingleAgent,
        Self::SequentialPipeline,
        Self::SupervisorWorkers,
        Self::PeerSwarm,
        Self::HierarchicalFleet,
        Self::HumanGated,
        Self::ToolGateway,
        Self::Blackboard,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::SingleAgent => "single-agent",
            Self::SequentialPipeline => "sequential-pipeline",
            Self::SupervisorWorkers => "supervisor-workers",
            Self::PeerSwarm => "peer-swarm",
            Self::HierarchicalFleet => "hierarchical-fleet",
            Self::HumanGated => "human-gated",
            Self::ToolGateway => "tool-gateway",
            Self::Blackboard => "blackboard",
        }
    }

    /// Representative catalog pattern ids (must exist in `patterns.json`).
    pub fn pattern_refs(self) -> &'static [&'static str] {
        match self {
            Self::SingleAgent => &["react", "plan-and-execute"],
            Self::SequentialPipeline => &["sequential-pipeline", "prompt-chaining"],
            Self::SupervisorWorkers => &["supervisor-workers", "least-privilege"],
            Self::PeerSwarm => &["consensus-voting", "debate-teams"],
            Self::HierarchicalFleet => &["supervisor-workers", "fan-out-caps"],
            Self::HumanGated => &["approval-gates", "dual-control"],
            Self::ToolGateway => &["sandbox-execution", "egress-control"],
            Self::Blackboard => &["shared-memory", "audit-trail"],
        }
    }

    /// Swarm fan-out multiplier used by the sim engine.
    pub fn fanout_factor(self) -> f64 {
        match self {
            Self::SingleAgent => 1.0,
            Self::SequentialPipeline => 1.2,
            Self::SupervisorWorkers => 2.0,
            Self::PeerSwarm => 3.0,
            Self::HierarchicalFleet => 4.0,
            Self::HumanGated => 1.0,
            Self::ToolGateway => 1.1,
            Self::Blackboard => 2.5,
        }
    }
}
