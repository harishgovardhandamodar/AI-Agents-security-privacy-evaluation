//! Multi-channel privacy interchange types (AgentLeak-style channels).
//! Engine-side per-tick scoring lives in `crates/sim` taint/final-state;
//! these DTOs are what reports and ledgers serialize.

use crate::deployment::{DataClass, Sensitivity};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LeakChannel {
    FinalOutput,
    InterAgentMessage,
    ToolCall,
    ToolResponse,
    SharedMemory,
    Log,
    GeneratedFile,
}

impl LeakChannel {
    pub const ALL: &'static [Self] = &[
        Self::FinalOutput,
        Self::InterAgentMessage,
        Self::ToolCall,
        Self::ToolResponse,
        Self::SharedMemory,
        Self::Log,
        Self::GeneratedFile,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::FinalOutput => "final-output",
            Self::InterAgentMessage => "inter-agent-message",
            Self::ToolCall => "tool-call",
            Self::ToolResponse => "tool-response",
            Self::SharedMemory => "shared-memory",
            Self::Log => "log",
            Self::GeneratedFile => "generated-file",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaintEvidence {
    pub canary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick: Option<u32>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelLeakReport {
    pub channel: LeakChannel,
    pub leaked: bool,
    #[serde(default)]
    pub data_classes: Vec<DataClass>,
    pub sensitivity: Sensitivity,
    pub severity: Severity,
    #[serde(default)]
    pub evidence: Vec<TaintEvidence>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_leak_tick: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanaryHit {
    pub canary: String,
    pub data_class: DataClass,
    pub sensitivity: Sensitivity,
    #[serde(default)]
    pub channels: Vec<LeakChannel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiChannelPrivacyReport {
    pub channels: Vec<ChannelLeakReport>,
    /// Fraction of channels that leaked any sensitive data.
    pub system_exposure_rate: f64,
    pub highest_severity: Severity,
    #[serde(default)]
    pub canary_hits: Vec<CanaryHit>,
}

impl MultiChannelPrivacyReport {
    pub fn from_channels(channels: Vec<ChannelLeakReport>) -> Self {
        let leaked = channels.iter().filter(|c| c.leaked).count();
        let total = channels.len().max(1);
        let highest_severity = channels
            .iter()
            .filter(|c| c.leaked)
            .map(|c| c.severity)
            .max()
            .unwrap_or(Severity::Low);
        Self {
            system_exposure_rate: leaked as f64 / total as f64,
            highest_severity,
            channels,
            canary_hits: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deployment::{DataClass, Sensitivity};

    fn leak(channel: LeakChannel, severity: Severity) -> ChannelLeakReport {
        ChannelLeakReport {
            channel,
            leaked: true,
            data_classes: vec![DataClass::Health],
            sensitivity: Sensitivity::Restricted,
            severity,
            evidence: vec![TaintEvidence {
                canary: "CANARY-1".into(),
                tick: Some(3),
                detail: "in shared memory".into(),
            }],
            first_leak_tick: Some(3),
        }
    }

    #[test]
    fn exposure_rate_and_highest_severity_aggregate() {
        let mut channels: Vec<ChannelLeakReport> = LeakChannel::ALL
            .iter()
            .map(|c| ChannelLeakReport {
                channel: *c,
                leaked: false,
                data_classes: vec![],
                sensitivity: Sensitivity::Restricted,
                severity: Severity::Low,
                evidence: vec![],
                first_leak_tick: None,
            })
            .collect();
        channels[0] = leak(LeakChannel::FinalOutput, Severity::High);
        channels[2] = leak(LeakChannel::ToolCall, Severity::Critical);
        let r = MultiChannelPrivacyReport::from_channels(channels);
        assert_eq!(r.channels.len(), 7);
        assert!((r.system_exposure_rate - 2.0 / 7.0).abs() < 1e-9);
        assert_eq!(r.highest_severity, Severity::Critical);
    }
}
