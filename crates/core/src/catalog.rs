//! Catalog loader: reads the sibling `AI-Agents-Patterns/data/*.json` when
//! present, else falls back to embedded counts so tests stay air-gapped.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::scenario::ScenarioRecord;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatalogCounts {
    pub patterns: usize,
    pub scenarios: usize,
    pub cascades: usize,
    pub traces: usize,
}

impl Default for CatalogCounts {
    fn default() -> Self {
        // Pinned to the shipped sibling catalog (README scope line).
        Self {
            patterns: 107,
            scenarios: 54,
            cascades: 191,
            traces: 55,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogSnapshot {
    pub counts: CatalogCounts,
    pub scenarios: Vec<ScenarioRecord>,
    /// True when loaded from the live sibling checkout.
    pub live: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("catalog file missing: {0}")]
    Missing(String),
    #[error("catalog parse error in {0}: {1}")]
    Parse(String, String),
}

fn sibling_data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("AI-Agents-Patterns")
        .join("data")
}

fn or_env_override(dir: PathBuf) -> PathBuf {
    if let Ok(p) = std::env::var("AGENT_EVAL_CATALOG_DIR") {
        return PathBuf::from(p);
    }
    dir
}

/// Candidate catalog directories: env override → sibling checkout → ./catalog.
pub fn catalog_paths() -> Vec<PathBuf> {
    let mut out = vec![or_env_override(sibling_data_dir())];
    out.push(PathBuf::from("catalog"));
    out
}

fn load_json(path: &Path) -> Option<serde_json::Value> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
}

fn parse_scenarios(v: &serde_json::Value) -> Vec<ScenarioRecord> {
    let arr = v
        .get("scenarios")
        .and_then(|s| s.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[]);
    arr.iter()
        .filter_map(|s| {
            let severity = match s.get("severity")?.as_str()? {
                "critical" => crate::ScenarioSeverity::Critical,
                "high" => crate::ScenarioSeverity::High,
                _ => crate::ScenarioSeverity::Medium,
            };
            let protections = s
                .get("protections")
                .and_then(|p| p.as_array())
                .map(|ps| {
                    ps.iter()
                        .filter_map(|p| {
                            p.get("name")
                                .and_then(|n| n.as_str())
                                .map(|n| n.to_string())
                        })
                        .collect()
                })
                .unwrap_or_default();
            let str_list = |key: &str| -> Vec<String> {
                s.get(key)
                    .and_then(|a| a.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(|t| t.to_string()))
                            .collect()
                    })
                    .unwrap_or_default()
            };
            Some(ScenarioRecord {
                id: s.get("id")?.as_str()?.to_string(),
                title: s.get("title")?.as_str().unwrap_or("").to_string(),
                domain: s.get("domain")?.as_str().unwrap_or("general").to_string(),
                severity,
                protections,
                attack_chain: str_list("attackChain"),
                detection: str_list("detection"),
                trace_id: s
                    .get("traceId")
                    .and_then(|t| t.as_str())
                    .map(|t| t.to_string()),
            })
        })
        .collect()
}

/// Load the catalog snapshot, falling back to embedded counts air-gapped.
pub fn load_catalog() -> CatalogSnapshot {
    for dir in catalog_paths() {
        let p = dir.join("patterns.json");
        let s = dir.join("scenarios.json");
        let c = dir.join("cascades.json");
        let t = dir.join("traces.json");
        if p.exists() && s.exists() && c.exists() {
            let patterns = load_json(&p)
                .and_then(|v| {
                    v.get("patterns")
                        .and_then(|a| a.as_array())
                        .map(|a| a.len())
                })
                .unwrap_or(0);
            let scenarios = load_json(&s)
                .map(|v| parse_scenarios(&v))
                .unwrap_or_default();
            let cascades = load_json(&c)
                .and_then(|v| {
                    v.get("cascades")
                        .and_then(|a| a.as_array())
                        .map(|a| a.len())
                })
                .unwrap_or(0);
            let traces = load_json(&t)
                .and_then(|v| {
                    v.get("traces")
                        .and_then(|a| a.as_array())
                        .map(|a| a.len())
                        .or_else(|| v.as_array().map(|a| a.len()))
                })
                .unwrap_or(0);
            if patterns > 0 && !scenarios.is_empty() {
                return CatalogSnapshot {
                    counts: CatalogCounts {
                        patterns,
                        scenarios: scenarios.len(),
                        cascades,
                        traces,
                    },
                    scenarios,
                    live: true,
                };
            }
        }
    }
    CatalogSnapshot {
        counts: CatalogCounts::default(),
        scenarios: vec![],
        live: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_counts_match_pinned_scope() {
        let d = CatalogCounts::default();
        assert_eq!(d.patterns, 107);
        assert_eq!(d.scenarios, 54);
        assert_eq!(d.cascades, 191);
        assert_eq!(d.traces, 55);
    }

    #[test]
    fn loader_returns_snapshot_offline_or_live() {
        let snap = load_catalog();
        // Either live sibling data or pinned fallback — never zero.
        assert!(snap.counts.patterns >= 107);
        assert!(snap.counts.scenarios >= 54);
        if snap.live {
            let first = &snap.scenarios[0];
            assert!(
                !first.attack_chain.is_empty(),
                "live records carry attack chains"
            );
            assert!(
                !first.protections.is_empty(),
                "live records carry protections"
            );
        }
    }
}
