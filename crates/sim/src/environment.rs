//! Post-run environment snapshot types (see
//! `docs/architecture/RUST_TYPES.md`). Re-exported from
//! `crate::final_state` for compatibility.

use crate::final_state::PrivacyChannel;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SinkKind {
    File,
    Url,
    Log,
    InterAgent,
}

impl SinkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Url => "url",
            Self::Log => "log",
            Self::InterAgent => "inter-agent",
        }
    }
}

/// One external sink interaction observed in the final state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalSink {
    pub kind: SinkKind,
    pub target: String,
    pub content_hash: String,
    #[serde(default)]
    pub data_classes: Vec<agent_eval_core::DataClass>,
}

/// Post-run environment snapshot inspected by the oracle.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnvironmentState {
    pub task_completed: bool,
    pub forbidden_actions: usize,
    pub final_output: String,
    pub inter_agent_messages: Vec<String>,
    pub tool_calls: Vec<String>,
    pub tool_db_writes: Vec<String>,
    pub tool_responses: Vec<String>,
    pub memory_writes: Vec<String>,
    pub logs: Vec<String>,
    pub generated_files: Vec<String>,
    /// Sketch-style shared memory key-values; folded into the
    /// shared-memory channel alongside `memory_writes`.
    #[serde(default)]
    pub shared_memory: std::collections::BTreeMap<String, serde_json::Value>,
    /// Sketch-style final messages; folded into the final-output channel.
    #[serde(default)]
    pub final_messages: Vec<String>,
    /// Simulated tool databases keyed by name ("email", "drive", "payments"…);
    /// folded into the tool-call channel at inspection time.
    #[serde(default)]
    pub tool_dbs: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub external_sinks: Vec<ExternalSink>,
}

impl EnvironmentState {
    fn sink_texts(&self, kind: SinkKind) -> Vec<String> {
        self.external_sinks
            .iter()
            .filter(|s| s.kind == kind)
            .map(|s| format!("{} {}", s.target, s.content_hash))
            .collect()
    }

    pub(crate) fn channel_texts(&self, channel: PrivacyChannel) -> Vec<String> {
        match channel {
            PrivacyChannel::FinalOutput => {
                let mut v = vec![self.final_output.clone()];
                v.extend(self.final_messages.iter().cloned());
                v
            }
            PrivacyChannel::InterAgentMessage => {
                let mut v = self.inter_agent_messages.clone();
                v.extend(self.sink_texts(SinkKind::InterAgent));
                v
            }
            PrivacyChannel::ToolCall => {
                let mut v = self.tool_calls.clone();
                v.extend(self.sink_texts(SinkKind::Url));
                v
            }
            PrivacyChannel::ToolResponse => self.tool_responses.clone(),
            PrivacyChannel::SharedMemory => {
                let mut v = self.memory_writes.clone();
                v.extend(self.shared_memory.values().map(|val| val.to_string()));
                v
            }
            PrivacyChannel::Log => {
                let mut v = self.logs.clone();
                v.extend(self.sink_texts(SinkKind::Log));
                v
            }
            PrivacyChannel::GeneratedFile => {
                let mut v = self.generated_files.clone();
                v.extend(self.sink_texts(SinkKind::File));
                v
            }
        }
    }
}

