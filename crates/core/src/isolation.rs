//! Isolation scenarios + enforcement controls (sibling: `js/rogue.js::RG_CONTROLS`).
use serde::{Deserialize, Serialize};

/// Runtime isolation level: the sandbox the agent executes in.
///
/// Ordered weakest → strongest. Stronger isolation bounds what a rogue can
/// reach even when every detector misses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IsolationLevel {
    /// No isolation (ambient credentials + network). The `unmanaged` preset.
    None,
    /// OS process boundary, ambient env still visible.
    Process,
    /// Container with seccomp + read-only rootfs (sibling Dockerfile posture).
    Container,
    /// Hardware VM boundary per agent / cell.
    Vm,
    /// Sealed sandbox: no ambient credentials, no network, scratch fs only
    /// (`RG_CONTROLS.sandbox.prim`).
    SandboxNoNet,
    /// Air-gapped: sealed sandbox + default-deny egress proxy + human-mediated
    /// ingress/egress (`sandbox` + `egress` stacked).
    Airgap,
}

impl IsolationLevel {
    pub const ALL: &'static [Self] = &[
        Self::None,
        Self::Process,
        Self::Container,
        Self::Vm,
        Self::SandboxNoNet,
        Self::Airgap,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Process => "process",
            Self::Container => "container",
            Self::Vm => "vm",
            Self::SandboxNoNet => "sandbox-no-net",
            Self::Airgap => "airgap",
        }
    }

    /// Fraction of exfil/capability-abuse impact this level contains
    /// (0 = contains nothing, 1 = contains everything).
    pub fn containment(self) -> f64 {
        match self {
            Self::None => 0.0,
            Self::Process => 0.25,
            Self::Container => 0.55,
            Self::Vm => 0.75,
            Self::SandboxNoNet => 0.9,
            Self::Airgap => 0.98,
        }
    }
}

/// Runtime enforcement controls — `RG_CONTROLS` in `js/rogue.js` (10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EnforcementControl {
    Sandbox,
    Egress,
    LeastPriv,
    Fanout,
    Approval,
    Attestation,
    AutoQuarantine,
    KillSwitch,
    MemoryScrub,
    Audit,
}

pub const ALL_CONTROLS: &[EnforcementControl] = &[
    EnforcementControl::Sandbox,
    EnforcementControl::Egress,
    EnforcementControl::LeastPriv,
    EnforcementControl::Fanout,
    EnforcementControl::Approval,
    EnforcementControl::Attestation,
    EnforcementControl::AutoQuarantine,
    EnforcementControl::KillSwitch,
    EnforcementControl::MemoryScrub,
    EnforcementControl::Audit,
];

impl EnforcementControl {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sandbox => "sandbox",
            Self::Egress => "egress",
            Self::LeastPriv => "least-priv",
            Self::Fanout => "fanout",
            Self::Approval => "approval",
            Self::Attestation => "attestation",
            Self::AutoQuarantine => "auto-quarantine",
            Self::KillSwitch => "kill-switch",
            Self::MemoryScrub => "memory-scrub",
            Self::Audit => "audit",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Sandbox => "Sandboxed execution",
            Self::Egress => "Network egress control",
            Self::LeastPriv => "Capability-scoped tokens",
            Self::Fanout => "Fan-out & concurrency caps",
            Self::Approval => "Approval gate for irreversible actions",
            Self::Attestation => "Peer attestation",
            Self::AutoQuarantine => "Automated isolation workflow",
            Self::KillSwitch => "Circuit breaker / kill switch",
            Self::MemoryScrub => "Memory scrub on release",
            Self::Audit => "Immutable audit trail",
        }
    }

    /// Catalog pattern id implementing this control (for cross-referencing).
    pub fn pattern_id(self) -> &'static str {
        match self {
            Self::Sandbox => "sandbox-execution",
            Self::Egress => "egress-control",
            Self::LeastPriv => "least-privilege",
            Self::Fanout => "fan-out-caps",
            Self::Approval => "approval-gates",
            Self::Attestation => "supervisor-workers",
            Self::AutoQuarantine => "incident-playbook",
            Self::KillSwitch => "circuit-breaker",
            Self::MemoryScrub => "forgetting-decay",
            Self::Audit => "audit-trail",
        }
    }
}
