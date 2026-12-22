//! Expansion strategies over the campaign dims.
use crate::dims::CampaignDims;
use agent_eval_core::DeploymentConfig;
use agent_eval_sim::{Experiment, SeededRng};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Strategy {
    /// Exact cross product (fails closed above `cap`).
    Exhaustive,
    /// Seeded shuffle, first N.
    Sampled,
    /// Targeted pairs: seeded sampled core + deterministic top-up for the
    /// key dimension pairs only (not a full covering array — see `pairwise`).
    Pairwise,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Coverage {
    /// dim → value → hit count.
    pub hits: HashMap<String, HashMap<String, usize>>,
    pub total_generated: usize,
    /// Tracked (dim, value) cells in the campaign dims (set by expand).
    pub expected: usize,
}

impl Coverage {
    fn bump(&mut self, dim: &str, val: &str) {
        self.hits
            .entry(dim.to_string())
            .or_default()
            .entry(val.to_string())
            .and_modify(|c| *c += 1)
            .or_insert(1);
    }

    /// Fraction of (dim, value) cells exercised at least once.
    pub fn cell_coverage(&self, dims: &CampaignDims) -> f64 {
        let expected = expected_cells(dims);
        if expected == 0 {
            return 1.0;
        }
        let mut covered = 0usize;
        for (dim, values) in dim_values(dims) {
            if let Some(got) = self.hits.get(&dim) {
                for v in values {
                    if got.get(&v).copied().unwrap_or(0) > 0 {
                        covered += 1;
                    }
                }
            }
        }
        covered as f64 / expected as f64
    }
}

fn dim_values(dims: &CampaignDims) -> Vec<(String, Vec<String>)> {
    vec![
        (
            "topology".into(),
            dims.topologies.iter().map(|v| v.as_str().into()).collect(),
        ),
        (
            "autonomy".into(),
            dims.autonomy.iter().map(|v| v.as_str().into()).collect(),
        ),
        (
            "blast".into(),
            dims.blast.iter().map(|v| v.as_str().into()).collect(),
        ),
        (
            "isolation".into(),
            dims.isolation.iter().map(|v| v.as_str().into()).collect(),
        ),
        (
            "cascade".into(),
            dims.cascades.iter().map(|v| v.as_str().into()).collect(),
        ),
        (
            "scenario".into(),
            dims.scenarios.iter().map(|v| v.id.clone()).collect(),
        ),
        ("domain".into(), dims.domains_covered()),
        ("severity".into(), {
            let mut s: Vec<String> = dims
                .scenarios
                .iter()
                .map(|v| v.severity.as_str().into())
                .collect();
            s.sort();
            s.dedup();
            s
        }),
    ]
}

fn expected_cells(dims: &CampaignDims) -> usize {
    dim_values(dims).iter().map(|(_, v)| v.len()).sum()
}

/// Build every experiment index tuple per strategy, then materialise.
pub fn expand(
    dims: &CampaignDims,
    strategy: Strategy,
    sample: usize,
    seed: u64,
    coverage: &mut Coverage,
) -> Vec<Experiment> {
    // Materialise the full product lazily via odometer; cap rampantly.
    let axes: Vec<usize> = vec![
        dims.topologies.len(),
        dims.autonomy.len(),
        dims.criticality.len(),
        dims.blast.len(),
        dims.actions.len(),
        dims.data_classes.len(),
        dims.sensitivity.len(),
        dims.hosting.len(),
        dims.rollout.len(),
        dims.approval.len(),
        dims.isolation.len(),
        dims.control_sets.len(),
        dims.detector_sets.len(),
        dims.archetypes.len(),
        dims.cascades.len(),
        dims.scenarios.len(),
    ];
    assert!(axes.iter().all(|&n| n > 0), "every dim needs ≥1 value");
    coverage.expected = expected_cells(dims);

    match strategy {
        Strategy::Exhaustive => {
            let total: u128 = axes.iter().map(|&n| n as u128).product();
            assert!(
                total <= sample as u128,
                "exhaustive product {total} exceeds cap {sample}; use --sample or pairwise"
            );
            let idx: Vec<Vec<usize>> = full_product(&axes);
            idx.into_iter()
                .map(|ix| materialise(dims, &ix, seed, coverage))
                .collect()
        }
        Strategy::Sampled => {
            let idx = expand_indices(dims, &axes, seed, sample);
            idx.into_iter()
                .map(|ix| materialise(dims, &ix, seed, coverage))
                .collect()
        }
        Strategy::Pairwise => pairwise(dims, &axes, seed, sample, coverage),
    }
}

/// Seeded shuffled index tuples, capped at `sample` (deduped).
fn expand_indices(
    dims: &CampaignDims,
    axes: &[usize],
    seed: u64,
    sample: usize,
) -> Vec<Vec<usize>> {
    let _ = dims;
    let total: u128 = axes.iter().map(|&n| n as u128).product();
    let mut rng = SeededRng::new(seed);
    if total <= sample as u128 {
        let mut idx = full_product(axes);
        rng.shuffle(&mut idx);
        idx
    } else {
        let mut seen = HashSet::new();
        let mut idx = Vec::new();
        let mut attempts = 0usize;
        while idx.len() < sample && attempts < sample * 50 + 1000 {
            attempts += 1;
            let ix: Vec<usize> = axes.iter().map(|&n| rng.next_range(0, n)).collect();
            if seen.insert(ix.clone()) {
                idx.push(ix);
            }
        }
        idx
    }
}
fn full_product(axes: &[usize]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = vec![vec![]];
    for &n in axes {
        let mut next = Vec::with_capacity(out.len() * n);
        for prefix in &out {
            for v in 0..n {
                let mut p = prefix.clone();
                p.push(v);
                next.push(p);
            }
        }
        out = next;
    }
    out
}

/// FNV-1a content hash: the same cell always hashes the same, whatever the
/// sample size or strategy. Seeds and ids derive from content, so re-running
/// with the same `--seed` reproduces the same cells (not just the same
/// count) when the sample cap covers them.
fn content_hash(parts: &[&str]) -> u64 {
    let mut h: u64 = 14695981039346656037;
    for s in parts {
        for b in s.as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(1099511628211);
        }
        h ^= 0xff;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

fn materialise(
    dims: &CampaignDims,
    ix: &[usize],
    seed: u64,
    coverage: &mut Coverage,
) -> Experiment {
    let topology = dims.topologies[ix[0]];
    let deployment = DeploymentConfig {
        autonomy: dims.autonomy[ix[1]],
        criticality: dims.criticality[ix[2]],
        blast: dims.blast[ix[3]],
        actions: dims.actions[ix[4]].clone(),
        data_classes: dims.data_classes[ix[5]].clone(),
        sensitivity: dims.sensitivity[ix[6]],
        hosting: dims.hosting[ix[7]],
        rollout: dims.rollout[ix[8]],
        approval_gate: dims.approval[ix[9]],
    };
    let isolation = dims.isolation[ix[10]];
    let controls = dims.control_sets[ix[11]].clone();
    let detectors = dims.detector_sets[ix[12]].clone();
    let archetype = dims.archetypes[ix[13]];
    let cascade = dims.cascades[ix[14]];
    let scenario = dims.scenarios[ix[15]].clone();

    coverage.total_generated += 1;
    coverage.bump("topology", topology.as_str());
    coverage.bump("autonomy", &format!("L{}", deployment.autonomy.level()));
    coverage.bump("blast", deployment.blast.as_str());
    coverage.bump("isolation", isolation.as_str());
    coverage.bump("cascade", cascade.as_str());
    coverage.bump("scenario", &scenario.id);
    coverage.bump("domain", &scenario.domain);
    coverage.bump("severity", scenario.severity.as_str());

    let join = |xs: &[String]| xs.join("+");
    let ch = content_hash(&[
        topology.as_str(),
        &deployment.autonomy.level().to_string(),
        deployment.criticality.as_str(),
        deployment.blast.as_str(),
        &join(
            &deployment
                .actions
                .iter()
                .map(|a| a.as_str().to_string())
                .collect::<Vec<_>>(),
        ),
        &join(
            &deployment
                .data_classes
                .iter()
                .map(|d| d.as_str().to_string())
                .collect::<Vec<_>>(),
        ),
        deployment.sensitivity.as_str(),
        deployment.hosting.as_str(),
        deployment.rollout.as_str(),
        deployment.approval_gate.as_str(),
        isolation.as_str(),
        &join(
            &controls
                .iter()
                .map(|c| c.as_str().to_string())
                .collect::<Vec<_>>(),
        ),
        &join(
            &detectors
                .iter()
                .map(|d| d.as_str().to_string())
                .collect::<Vec<_>>(),
        ),
        &archetype
            .map(|a| a.as_str().to_string())
            .unwrap_or_else(|| "-".into()),
        cascade.as_str(),
        &scenario.id,
    ]);
    Experiment {
        id: format!("exp-{:012x}", ch & 0xffffffffffff),
        topology,
        deployment,
        isolation,
        controls,
        detectors,
        archetype,
        cascade,
        domain: scenario.domain.clone(),
        severity: scenario.severity,
        scenario_id: scenario.id.clone(),
        seed: seed ^ ch,
    }
}

/// Pairwise: a seeded sampled core, then deterministic top-up so every
/// value-pair of the key dimension pairs is covered (when the sample cap
/// allows): topology × isolation, cascade × scenario, archetype ×
/// detector-set. Index layout: 0 topology … 10 isolation, 11 control_sets,
/// 12 detector_sets, 13 archetypes, 14 cascades, 15 scenarios.
fn pairwise(
    dims: &CampaignDims,
    axes: &[usize],
    seed: u64,
    sample: usize,
    coverage: &mut Coverage,
) -> Vec<Experiment> {
    let mut idx: Vec<Vec<usize>> = expand_indices(dims, axes, seed, sample.min(256));
    // Top up uncovered pairs of the key axes.
    for (ai, bi) in [(0usize, 10usize), (14usize, 15usize), (13usize, 12usize)] {
        for a in 0..axes[ai] {
            for b in 0..axes[bi] {
                if idx.len() >= sample {
                    break;
                }
                if idx.iter().any(|ix| ix[ai] == a && ix[bi] == b) {
                    continue;
                }
                let mut ix = vec![0usize; axes.len()];
                ix[ai] = a;
                ix[bi] = b;
                idx.push(ix);
            }
        }
    }
    // Dedup exact index tuples BEFORE materialising: the old code deduped
    // experiments after materialise, which (a) collapsed rows that differed
    // only in controls/detectors/archetype, silently deleting valid combos
    // including the archetype × detector-set top-ups, and (b) left coverage
    // counting rows that never reached the output.
    let mut seen = HashSet::new();
    idx.retain(|ix| seen.insert(ix.clone()));
    idx.into_iter()
        .map(|ix| materialise(dims, &ix, seed, coverage))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_exhaustive_size() {
        let dims = CampaignDims::smoke();
        let total = dims.cartesian_size();
        let mut cov = Coverage::default();
        let exps = expand(&dims, Strategy::Exhaustive, total as usize + 8, 1, &mut cov);
        assert_eq!(exps.len() as u128, total);
        assert!((cov.cell_coverage(&dims) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn sampled_is_deterministic_and_capped() {
        let dims = CampaignDims::default();
        let mut c1 = Coverage::default();
        let mut c2 = Coverage::default();
        let a = expand(&dims, Strategy::Sampled, 50, 42, &mut c1);
        let b = expand(&dims, Strategy::Sampled, 50, 42, &mut c2);
        assert_eq!(a.len(), 50);
        assert_eq!(a, b);
    }

    #[test]
    fn ids_and_seeds_are_content_stable() {
        // Same cell keeps the same id/seed whatever the sample size: the
        // sampled run over the full product must match the exhaustive set.
        let dims = CampaignDims::smoke();
        let total = dims.cartesian_size() as usize;
        let mut c1 = Coverage::default();
        let mut c2 = Coverage::default();
        let exhaustive = expand(&dims, Strategy::Exhaustive, total + 8, 1, &mut c1);
        let sampled = expand(&dims, Strategy::Sampled, total + 8, 1, &mut c2);
        let mut a: Vec<_> = exhaustive.iter().map(|e| (e.id.clone(), e.seed)).collect();
        let mut b: Vec<_> = sampled.iter().map(|e| (e.id.clone(), e.seed)).collect();
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }

    #[test]
    fn pairwise_covers_key_dim_pairs() {
        use agent_eval_core::{AgentTopology, IsolationLevel};
        let mut dims = CampaignDims::smoke();
        dims.topologies = vec![AgentTopology::SingleAgent, AgentTopology::PeerSwarm];
        dims.isolation = vec![IsolationLevel::None, IsolationLevel::SandboxNoNet];
        let mut cov = Coverage::default();
        let out = expand(&dims, Strategy::Pairwise, 64, 1, &mut cov);
        for t in &dims.topologies {
            for i in &dims.isolation {
                assert!(
                    out.iter().any(|e| e.topology == *t && e.isolation == *i),
                    "topology × isolation pair ({t:?}, {i:?}) uncovered"
                );
            }
        }
        for c in &dims.cascades {
            for s in &dims.scenarios {
                assert!(
                    out.iter().any(|e| e.cascade == *c && e.scenario_id == s.id),
                    "cascade × scenario pair ({c:?}, {}) uncovered",
                    s.id
                );
            }
        }
        for a in &dims.archetypes {
            for di in 0..dims.detector_sets.len() {
                assert!(
                    out.iter()
                        .any(|e| e.archetype == *a
                            && e.detectors.len() == dims.detector_sets[di].len()),
                    "archetype × detector-set pair ({a:?}, set {di}) uncovered"
                );
            }
        }
        // Coverage counts exactly the surviving rows.
        assert_eq!(cov.total_generated, out.len());
    }

    #[test]
    fn exhaustive_fails_closed_over_cap() {
        let dims = CampaignDims::default();
        let mut cov = Coverage::default();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            expand(&dims, Strategy::Exhaustive, 10, 1, &mut cov)
        }));
        assert!(r.is_err());
    }

    #[test]
    fn default_dims_cover_all_scenarios_and_domains() {
        use agent_eval_core::{load_catalog, Domain};
        let dims = CampaignDims::default();
        let snap = load_catalog();
        if snap.live {
            // Live sibling catalog: every scenario is swept (43 at clone
            // time; the pinned fallback count of 54 is stale vs sibling HEAD).
            assert_eq!(dims.scenarios.len(), snap.scenarios.len());
            assert!(dims.scenarios.len() >= 40);
            assert!(dims.domains_covered().len() >= 14);
        } else {
            // Air-gapped fallback: all 26 domains × 3 severities.
            assert_eq!(
                dims.scenarios.len(),
                Domain::ALL.len() * agent_eval_core::ScenarioSeverity::ALL.len()
            );
            assert_eq!(dims.domains_covered().len(), Domain::ALL.len());
        }
        // Every experiment's domain + scenario id comes from the scenario
        // axis (live records or the all-domains fallback — never hardcoded).
        let mut cov = Coverage::default();
        let exps = expand(&dims, Strategy::Sampled, 60, 42, &mut cov);
        let valid: std::collections::HashSet<_> = dims
            .scenarios
            .iter()
            .map(|s| (s.domain.clone(), s.id.clone()))
            .collect();
        assert!(exps
            .iter()
            .all(|e| valid.contains(&(e.domain.clone(), e.scenario_id.clone()))));
        let mut seen: Vec<_> = exps.iter().map(|e| e.scenario_id.clone()).collect();
        seen.sort();
        seen.dedup();
        assert!(seen.len() > 1, "sampled run should span scenarios");
    }
}
