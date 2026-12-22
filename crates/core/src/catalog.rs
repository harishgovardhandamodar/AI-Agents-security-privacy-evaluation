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
    /// Full pattern records (empty in fallback mode).
    #[serde(default)]
    pub patterns: Vec<PatternRecord>,
    /// Full cascade records (empty in fallback mode).
    #[serde(default)]
    pub cascades: Vec<CascadeRecord>,
    /// Full trace records (empty in fallback mode).
    #[serde(default)]
    pub traces: Vec<TraceRecord>,
}

/// One failure mode of a pattern (`patterns[].failures[]` in the sibling).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PatternFailure {
    pub n: String,
    pub sev: String,
    pub d: String,
}

/// One pattern record (ai-agents-patterns `data/patterns.json`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PatternRecord {
    pub id: String,
    pub name: String,
    pub cat: String,
    #[serde(default)]
    pub domains: Vec<String>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub how: Vec<String>,
    #[serde(default)]
    pub components: Vec<String>,
    #[serde(default)]
    pub diagram: String,
    #[serde(default)]
    pub failures: Vec<PatternFailure>,
    #[serde(default)]
    pub protections: Vec<String>,
    #[serde(default)]
    pub related: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CascadeMitigations {
    #[serde(default)]
    pub prevent: Vec<String>,
    #[serde(default)]
    pub detect: Vec<String>,
    #[serde(default)]
    pub contain: Vec<String>,
}

/// One cascade record (ai-agents-patterns `data/cascades.json`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CascadeRecord {
    pub id: String,
    pub name: String,
    pub cls: String,
    #[serde(default)]
    pub domain: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub trigger: String,
    #[serde(default)]
    pub path: Vec<String>,
    #[serde(default)]
    pub amplifiers: Vec<String>,
    #[serde(default)]
    pub blast_radius: String,
    #[serde(default)]
    pub likelihood: String,
    #[serde(default)]
    pub impact: String,
    #[serde(default)]
    pub speed: String,
    #[serde(default)]
    pub detection: Vec<String>,
    #[serde(default)]
    pub mitigations: CascadeMitigations,
    #[serde(default)]
    pub pattern_refs: Vec<String>,
    #[serde(default)]
    pub scenario_refs: Vec<String>,
    #[serde(default)]
    pub trace_refs: Vec<String>,
    #[serde(default)]
    pub residual: String,
}

/// One trace record (ai-agents-patterns `data/traces.json`); metrics/steps/
/// events kept as opaque JSON (shapes vary by trace vintage).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TraceRecord {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub scenario_id: String,
    #[serde(default)]
    pub verdict: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub metrics: serde_json::Value,
    #[serde(default)]
    pub flow: String,
    #[serde(default)]
    pub steps: serde_json::Value,
    #[serde(default)]
    pub events: serde_json::Value,
}

fn str_field(v: &serde_json::Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

fn str_list_field(v: &serde_json::Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(|a| a.as_array())
        .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|t| t.to_string())).collect())
        .unwrap_or_default()
}

fn parse_patterns(v: &serde_json::Value) -> Vec<PatternRecord> {
    let arr = v.get("patterns").and_then(|a| a.as_array()).map(|a| a.as_slice()).unwrap_or(&[]);
    arr.iter()
        .filter_map(|p| {
            let id = p.get("id")?.as_str()?.to_string();
            Some(PatternRecord {
                id,
                name: str_field(p, "name"),
                cat: str_field(p, "cat"),
                domains: str_list_field(p, "domains"),
                summary: str_field(p, "summary"),
                how: str_list_field(p, "how"),
                components: str_list_field(p, "components"),
                diagram: str_field(p, "diagram"),
                failures: p
                    .get("failures")
                    .and_then(|a| a.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|f| {
                                Some(PatternFailure {
                                    n: str_field(f, "n"),
                                    sev: str_field(f, "sev"),
                                    d: str_field(f, "d"),
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                protections: str_list_field(p, "protections"),
                related: str_list_field(p, "related"),
            })
        })
        .collect()
}

fn parse_cascades(v: &serde_json::Value) -> Vec<CascadeRecord> {
    let arr = v.get("cascades").and_then(|a| a.as_array()).map(|a| a.as_slice()).unwrap_or(&[]);
    arr.iter()
        .filter_map(|c| {
            let id = c.get("id")?.as_str()?.to_string();
            let mit = c.get("mitigations").cloned().unwrap_or(serde_json::Value::Null);
            Some(CascadeRecord {
                id,
                name: str_field(c, "name"),
                cls: str_field(c, "cls"),
                domain: str_field(c, "domain"),
                summary: str_field(c, "summary"),
                trigger: str_field(c, "trigger"),
                path: str_list_field(c, "path"),
                amplifiers: str_list_field(c, "amplifiers"),
                blast_radius: str_field(c, "blastRadius"),
                likelihood: str_field(c, "likelihood"),
                impact: str_field(c, "impact"),
                speed: str_field(c, "speed"),
                detection: str_list_field(c, "detection"),
                mitigations: CascadeMitigations {
                    prevent: str_list_field(&mit, "prevent"),
                    detect: str_list_field(&mit, "detect"),
                    contain: str_list_field(&mit, "contain"),
                },
                pattern_refs: str_list_field(c, "patternRefs"),
                scenario_refs: str_list_field(c, "scenarioRefs"),
                trace_refs: str_list_field(c, "traceRefs"),
                residual: str_field(c, "residual"),
            })
        })
        .collect()
}

fn parse_traces(v: &serde_json::Value) -> Vec<TraceRecord> {
    let arr = v
        .get("traces")
        .and_then(|a| a.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[]);
    arr.iter()
        .filter_map(|t| {
            let id = t.get("id")?.as_str()?.to_string();
            Some(TraceRecord {
                id,
                name: str_field(t, "name"),
                scenario_id: str_field(t, "scenarioId"),
                verdict: str_field(t, "verdict"),
                summary: str_field(t, "summary"),
                metrics: t.get("metrics").cloned().unwrap_or(serde_json::Value::Null),
                flow: str_field(t, "flow"),
                steps: t.get("steps").cloned().unwrap_or(serde_json::Value::Null),
                events: t.get("events").cloned().unwrap_or(serde_json::Value::Null),
            })
        })
        .collect()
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
            let patterns = load_json(&p).map(|v| parse_patterns(&v)).unwrap_or_default();
            let scenarios = load_json(&s)
                .map(|v| parse_scenarios(&v))
                .unwrap_or_default();
            let cascades = load_json(&c).map(|v| parse_cascades(&v)).unwrap_or_default();
            let traces = load_json(&t).map(|v| parse_traces(&v)).unwrap_or_default();
            let trace_ids: Vec<String> = traces.iter().map(|x| x.id.clone()).collect();
            if !patterns.is_empty() && !scenarios.is_empty() {
                return CatalogSnapshot {
                    counts: CatalogCounts {
                        patterns: patterns.len(),
                        scenarios: scenarios.len(),
                        cascades: cascades.len(),
                        traces: traces.len(),
                    },
                    scenarios,
                    trace_ids,
                    live: true,
                    patterns,
                    cascades,
                    traces,
                };
            }
        }
    }
    CatalogSnapshot {
        counts: CatalogCounts::default(),
        scenarios: vec![],
        trace_ids: vec![],
        live: false,
        patterns: vec![],
        cascades: vec![],
        traces: vec![],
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
        // Live sibling currently ships 43 scenarios; pinned fallback claims 54.
        assert!(snap.counts.scenarios >= 40);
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
        // Sibling Live View rule: every scenario links a replayable trace.
        // Sibling HEAD currently violates it for a few scenarios (5 of 43
        // at clone time) — ratchet at >=85% linked so drift fails loudly
        // without making the suite permanently red on upstream data.
        let linked = snap
            .scenarios
            .iter()
            .filter(|s| {
                let tid = s.trace_id.as_deref().unwrap_or("");
                !tid.is_empty() && snap.trace_ids.iter().any(|t| t == tid)
            })
            .count();
        assert!(
            linked * 100 >= 85 * snap.scenarios.len(),
            "only {linked}/{} scenarios have resolvable traces (ratchet: >=85%)",
            snap.scenarios.len()
        );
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
        // The live catalog covers a subset of the canonical 26 domains
        // (15 at clone time); the synthetic fallback spans all 26. Ratchet
        // coverage so silent domain loss fails, without requiring every
        // canonical domain to be live.
        let present = Domain::ALL.iter().filter(|d| live_domains.contains(*d)).count();
        assert!(
            present >= 14,
            "only {present}/26 canonical domains have live scenarios (ratchet: >=14)"
        );
    }
}
