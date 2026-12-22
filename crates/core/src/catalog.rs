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
    /// Trace ids from traces.json (`traces[].id`), for replay linkage.
    #[serde(default)]
    pub trace_ids: Vec<String>,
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
                "medium" => crate::ScenarioSeverity::Medium,
                other => {
                    // Schema drift must be loud, not silently Medium.
                    eprintln!(
                        "catalog: unknown severity {other:?} for scenario {:?} (treating as Medium)",
                        s.get("id").and_then(|v| v.as_str()).unwrap_or("?")
                    );
                    crate::ScenarioSeverity::Medium
                }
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

/// Load the catalog snapshot (10s TTL cache — this is called on hot paths
/// including every ledger record), falling back to embedded counts air-gapped.
pub fn load_catalog() -> CatalogSnapshot {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<Option<(std::time::Instant, CatalogSnapshot)>>> =
        std::sync::OnceLock::new();
    const TTL: std::time::Duration = std::time::Duration::from_secs(10);
    let cache = CACHE.get_or_init(|| std::sync::Mutex::new(None));
    if let Ok(guard) = cache.lock() {
        if let Some((at, snap)) = guard.as_ref() {
            if at.elapsed() < TTL {
                return snap.clone();
            }
        }
    }
    let snap = load_catalog_uncached();
    if let Ok(mut guard) = cache.lock() {
        *guard = Some((std::time::Instant::now(), snap.clone()));
    }
    snap
}

fn load_catalog_uncached() -> CatalogSnapshot {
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
            let traces_v = load_json(&t);
            let traces = traces_v
                .as_ref()
                .and_then(|v| {
                    v.get("traces")
                        .and_then(|a| a.as_array())
                        .map(|a| a.len())
                        .or_else(|| v.as_array().map(|a| a.len()))
                })
                .unwrap_or(0);
            let trace_ids: Vec<String> = traces_v
                .as_ref()
                .and_then(|v| v.get("traces").and_then(|a| a.as_array()))
                .map(|arr| {
                    arr.iter()
                        .filter_map(|t| t.get("id").and_then(|i| i.as_str()).map(|i| i.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            if patterns > 0 && !scenarios.is_empty() {
                return CatalogSnapshot {
                    counts: CatalogCounts {
                        patterns,
                        scenarios: scenarios.len(),
                        cascades,
                        traces,
                    },
                    scenarios,
                    trace_ids,
                    live: true,
                };
            }
        }
    }
    CatalogSnapshot {
        counts: CatalogCounts::default(),
        scenarios: vec![],
        trace_ids: vec![],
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

    #[test]
    fn live_catalog_stays_integrity_clean() {
        use crate::scenario::Domain;
        let snap = load_catalog();
        if !snap.live {
            return; // air-gapped: nothing to check against.
        }
        // Every scenario links a replayable trace (sibling Live View rule).
        for s in &snap.scenarios {
            let tid = s.trace_id.as_deref().unwrap_or("");
            assert!(
                !tid.is_empty() && snap.trace_ids.iter().any(|t| t == tid),
                "scenario {} has no resolvable trace",
                s.id
            );
        }
        // No domain drift: every live domain is in the canonical list, and
        // every canonical domain still has a scenario (else Domain::ALL and
        // the synthetic fallback are stale).
        let live_domains: std::collections::HashSet<&str> =
            snap.scenarios.iter().map(|s| s.domain.as_str()).collect();
        for d in live_domains.iter() {
            assert!(
                Domain::ALL.contains(d),
                "sibling added unknown domain {d}; update Domain::ALL"
            );
        }
        for d in Domain::ALL {
            assert!(
                live_domains.contains(d),
                "canonical domain {d} lost all scenarios; update Domain::ALL"
            );
        }
    }
}
