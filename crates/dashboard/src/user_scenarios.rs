//! User-created evaluation scenarios (Scenario Studio): persisted as JSONL
//! next to the agent store, merged into scenario resolution and listings.
//! A user scenario is a first-class citizen of Simulate/Playbook/Planner —
//! same resolution path as live catalog records.

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserScenario {
    pub id: String,
    pub title: String,
    pub domain: String,
    /// Wire severity: critical | high | medium.
    pub severity: String,
    /// Cascade class: inherent | derived | emergent | cascading.
    pub cascade: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cascade_record_id: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub attack_chain: Vec<String>,
    #[serde(default)]
    pub protections: Vec<String>,
    #[serde(default)]
    pub vector: String,
    pub created_at_ms: u128,
}

pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
        if out.len() >= 48 {
            break;
        }
    }
    out.trim_matches('-').to_string()
}

pub fn severity_of(s: &str) -> agent_eval_core::ScenarioSeverity {
    match s.to_lowercase().as_str() {
        "critical" => agent_eval_core::ScenarioSeverity::Critical,
        "high" => agent_eval_core::ScenarioSeverity::High,
        _ => agent_eval_core::ScenarioSeverity::Medium,
    }
}

pub fn load_user_scenarios(path: &Path) -> Vec<UserScenario> {
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    text.lines()
        .filter_map(|l| match serde_json::from_str::<UserScenario>(l) {
            Ok(r) => Some(r),
            Err(e) => {
                eprintln!("user-scenarios: skipping corrupt line in {}: {e}", path.display());
                None
            }
        })
        .collect()
}

pub fn append_user_scenario(path: &Path, rec: &UserScenario) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match std::fs::OpenOptions::new().create(true).append(true).open(path) {
        Ok(mut f) => {
            if let Err(e) = writeln!(f, "{}", serde_json::to_string(rec).unwrap_or_default()) {
                eprintln!("user-scenarios write failed ({}): {e}", path.display());
            } else if let Err(e) = f.sync_all() {
                eprintln!("user-scenarios fsync failed ({}): {e}", path.display());
            }
        }
        Err(e) => eprintln!("user-scenarios open failed ({}): {e}", path.display()),
    }
}

/// Rewrite the whole store without the given id (delete path; file is small).
pub fn rewrite_user_scenarios(path: &Path, recs: &[UserScenario]) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut text = String::new();
    for r in recs {
        text.push_str(&serde_json::to_string(r).unwrap_or_default());
        text.push('\n');
    }
    if let Err(e) = std::fs::write(path, text) {
        eprintln!("user-scenarios rewrite failed ({}): {e}", path.display());
    }
}
