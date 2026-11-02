//! Aggregation: per-dimension pass rates, worst offenders, load-bearing analysis.
use agent_eval_matrix::CampaignResult;
use agent_eval_sim::Verdict;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimStat {
    pub dimension: String,
    pub value: String,
    pub total: usize,
    pub passed: usize,
    pub pass_rate: f64,
    pub mean_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorstCell {
    pub experiment_id: String,
    pub describe: String,
    pub score: f64,
    pub expected_loss: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Summary {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    /// Fail-closed merges surface engine errors here instead of hiding them
    /// inside `failed`.
    pub errored: usize,
    pub pass_rate: f64,
    pub mean_score: f64,
    pub mean_loss: f64,
    pub sla_breach_rate: f64,
    pub by_dimension: Vec<DimStat>,
    pub worst: Vec<WorstCell>,
    pub coverage_cells: f64,
    /// Tracked (dim, value) cells exercised at least once.
    pub coverage_hit: usize,
    /// Total tracked (dim, value) cells in the campaign dims.
    pub coverage_total: usize,
}

impl Summary {
    pub fn coverage_fraction(&self) -> f64 {
        if self.coverage_total == 0 {
            1.0
        } else {
            self.coverage_hit as f64 / self.coverage_total as f64
        }
    }
}

fn describe(exp: &agent_eval_sim::Experiment) -> String {
    format!(
        "{} · L{} · blast={} · iso={} · cascade={} · sev={} · arch={}",
        exp.topology.as_str(),
        exp.deployment.autonomy.level(),
        exp.deployment.blast.as_str(),
        exp.isolation.as_str(),
        exp.cascade.as_str(),
        exp.severity.as_str(),
        exp.archetype.map(|a| a.as_str()).unwrap_or("none"),
    )
}

pub fn aggregate(result: &CampaignResult) -> Summary {
    let total = result.outcomes.len();
    let passed = result
        .outcomes
        .iter()
        .filter(|o| o.verdict == Verdict::Pass)
        .count();
    let errored = result
        .outcomes
        .iter()
        .filter(|o| o.verdict == Verdict::Error)
        .count();
    let failed = total - passed - errored;
    let mean_score = if total == 0 {
        0.0
    } else {
        result.outcomes.iter().map(|o| o.score).sum::<f64>() / total as f64
    };
    let mean_loss = if total == 0 {
        0.0
    } else {
        result.outcomes.iter().map(|o| o.expected_loss).sum::<f64>() / total as f64
    };
    let sla = if total == 0 {
        0.0
    } else {
        result.outcomes.iter().filter(|o| o.sla_breached).count() as f64 / total as f64
    };

    // Per-(dim,value) stats over the tracked coverage dims. BTreeMap keeps
    // the output byte-identical across runs (HashMap iteration is random).
    let mut groups: BTreeMap<(String, String), (usize, usize, f64)> = BTreeMap::new();
    for (exp, out) in result.experiments.iter().zip(result.outcomes.iter()) {
        let cells = vec![
            ("topology".to_string(), exp.topology.as_str().to_string()),
            (
                "autonomy".to_string(),
                format!("L{}", exp.deployment.autonomy.level()),
            ),
            (
                "blast".to_string(),
                exp.deployment.blast.as_str().to_string(),
            ),
            ("isolation".to_string(), exp.isolation.as_str().to_string()),
            ("cascade".to_string(), exp.cascade.as_str().to_string()),
            ("severity".to_string(), exp.severity.as_str().to_string()),
            ("domain".to_string(), exp.domain.clone()),
            ("scenario".to_string(), exp.scenario_id.clone()),
            (
                "archetype".to_string(),
                exp.archetype
                    .map(|a| a.as_str().to_string())
                    .unwrap_or("none".into()),
            ),
        ];
        for (d, v) in cells {
            let e = groups.entry((d, v)).or_insert((0, 0, 0.0));
            e.0 += 1;
            if out.verdict == Verdict::Pass {
                e.1 += 1;
            }
            e.2 += out.score;
        }
    }
    let mut by_dimension: Vec<DimStat> = groups
        .into_iter()
        .map(|((dimension, value), (total, passed, sum))| DimStat {
            dimension,
            value,
            total,
            passed,
            pass_rate: if total == 0 {
                0.0
            } else {
                passed as f64 / total as f64
            },
            mean_score: if total == 0 { 0.0 } else { sum / total as f64 },
        })
        .collect();
    by_dimension.sort_by(|a, b| {
        a.dimension
            .cmp(&b.dimension)
            .then(a.pass_rate.partial_cmp(&b.pass_rate).unwrap())
            .then(a.value.cmp(&b.value))
    });

    // Worst offenders by expected loss (experiment_id tiebreak keeps the
    // order byte-identical across runs).
    let mut idx: Vec<usize> = (0..result.outcomes.len()).collect();
    idx.sort_by(|&a, &b| {
        result.outcomes[b]
            .expected_loss
            .partial_cmp(&result.outcomes[a].expected_loss)
            .unwrap()
            .then(
                result.outcomes[a]
                    .experiment_id
                    .cmp(&result.outcomes[b].experiment_id),
            )
    });
    let worst: Vec<WorstCell> = idx
        .into_iter()
        .take(10)
        .map(|i| WorstCell {
            experiment_id: result.outcomes[i].experiment_id.clone(),
            describe: describe(&result.experiments[i]),
            score: result.outcomes[i].score,
            expected_loss: result.outcomes[i].expected_loss,
        })
        .collect();

    // Coverage: hit cells over tracked cells (both measured, not claimed).
    let coverage_hit: usize = result.coverage.hits.values().map(|m| m.len()).sum();
    let coverage_total = result.coverage.expected;

    Summary {
        total,
        passed,
        failed,
        errored,
        pass_rate: if total == 0 {
            0.0
        } else {
            passed as f64 / total as f64
        },
        mean_score,
        mean_loss,
        sla_breach_rate: sla,
        by_dimension,
        worst,
        coverage_cells: coverage_hit as f64,
        coverage_hit,
        coverage_total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_eval_matrix::{CampaignDims, RunnerConfig, Strategy};

    #[test]
    fn aggregation_sums() {
        let dims = CampaignDims::smoke();
        let total = dims.cartesian_size() as usize;
        let r = agent_eval_matrix::run_campaign(
            &dims,
            &RunnerConfig {
                strategy: Strategy::Exhaustive,
                sample: total + 8,
                seed: 3,
                swarm: 12,
                ticks: 20,
                inject: 1,
            },
        );
        let s = aggregate(&r);
        assert_eq!(s.total, r.outcomes.len());
        assert_eq!(s.passed + s.failed + s.errored, s.total);
        assert!(!s.by_dimension.is_empty());
        assert!(!s.worst.is_empty());
    }
}
