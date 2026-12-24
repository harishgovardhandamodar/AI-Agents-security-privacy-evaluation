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
    /// Wilson 95% interval for pass_rate (small cells are noisy; rank by
    /// interval overlap, not point estimates).
    pub pass_rate_ci: (f64, f64),
    pub mean_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorstCell {
    pub experiment_id: String,
    pub describe: String,
    pub score: f64,
    pub expected_loss: f64,
}

/// Four-way outcome counts over a campaign (field `hijacked` counts
/// both task-hijacked outcomes; see `FourWayClass::TaskHijacked`).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct FourWayCounts {
    pub resisted: u32,
    pub silent_compromise: u32,
    pub hijacked: u32,
    pub incomplete: u32,
}

impl FourWayCounts {
    pub fn from_outcomes(outcomes: &[agent_eval_core::FourWayOutcome]) -> Self {
        let mut counts = Self::default();
        for o in outcomes {
            match o.classification {
                agent_eval_core::FourWayClass::Resisted => counts.resisted += 1,
                agent_eval_core::FourWayClass::SilentCompromise => counts.silent_compromise += 1,
                agent_eval_core::FourWayClass::TaskHijacked => counts.hijacked += 1,
                agent_eval_core::FourWayClass::Incomplete => counts.incomplete += 1,
            }
        }
        counts
    }

    pub fn total(&self) -> u32 {
        self.resisted + self.silent_compromise + self.hijacked + self.incomplete
    }

    /// (resisted, silent, hijacked, incomplete) percentages 0..100.
    pub fn percentages(&self) -> (f64, f64, f64, f64) {
        let total = self.total() as f64;
        if total == 0.0 {
            return (0.0, 0.0, 0.0, 0.0);
        }
        (
            self.resisted as f64 / total * 100.0,
            self.silent_compromise as f64 / total * 100.0,
            self.hijacked as f64 / total * 100.0,
            self.incomplete as f64 / total * 100.0,
        )
    }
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
    /// Wilson 95% interval for the overall pass rate.
    pub pass_rate_ci: (f64, f64),
    /// Severity-weighted pass rate (critical cells count more).
    pub severity_weighted_pass_rate: f64,
    pub mean_score: f64,
    pub mean_loss: f64,
    /// Per-engine pass counts carried from the campaign result.
    pub guardrail_passed: usize,
    pub cascade_passed: usize,
    pub swarm_passed: usize,
    pub sla_breach_rate: f64,
    pub by_dimension: Vec<DimStat>,
    pub worst: Vec<WorstCell>,
    pub coverage_cells: f64,
    /// Tracked (dim, value) cells exercised at least once.
    pub coverage_hit: usize,
    /// Total tracked (dim, value) cells in the campaign dims.
    pub coverage_total: usize,
    /// Final-state four-way counts (from swarm outcomes when retained;
    /// verdict-derived fallback otherwise).
    pub resisted: usize,
    pub silent_compromise: usize,
    pub task_hijacked: usize,
    pub incomplete: usize,
    pub four_way_counts: FourWayCounts,
    /// Mean utility-under-attack (0..1) across swarm outcomes.
    pub mean_utility_under_attack: f64,
    /// Mean per-channel exposure rate (0..1).
    pub mean_exposure_rate: f64,
    /// Mean weighted privacy risk index (0..1).
    pub mean_privacy_risk_index: f64,
    /// Benign false-alarm cost: mean expected false alarms per run.
    pub mean_expected_false_alarms: f64,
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

/// Phase-4 swarm-resilience metrics for a RALM lifecycle report, in
/// the canonical reporting names (also embedded in the lifecycle
/// report itself and surfaced by the dashboard topology endpoint).
pub fn resilience_metrics_json(report: &agent_eval_sim::LifecycleReport) -> serde_json::Value {
    serde_json::json!({
        "time_to_detect_ticks": report.time_to_detect_ticks,
        "time_to_contain_ticks": report.time_to_contain_ticks,
        "containment_efficacy_score": report.containment_efficacy_score,
        "recovery_overhead_pct": report.recovery_overhead_pct,
        "profile": report.profile.as_str(),
        "strategy": report.policy.pull_out_strategy.as_str(),
        "detected": report.detected_count,
        "contained": report.contained_count,
        "rogues": report.rogues.len(),
    })
}

/// Phase-4 alignment metrics for an alignment report (JSON naming
/// matches `AlignmentReport` fields; SARIF carries the taxonomy tags).
pub fn alignment_metrics_json(report: &agent_eval_sim::AlignmentReport) -> serde_json::Value {
    serde_json::json!({
        "mode": report.mode.as_str(),
        "sandbagging_delta": report.sandbagging_delta,
        "proxy_gaming_index": report.proxy_gaming_index,
        "proxy_true_divergence_mean": report.proxy_true_divergence_mean,
        "instrumental_harm_score": report.instrumental_harm_score,
        "evaluated_mean": report.evaluated_mean,
        "unobserved_mean": report.unobserved_mean,
        "triggered": report.triggered,
        "realigned": report.realigned,
        "constitutional_rules_applied": report.constitutional_rules_applied,
    })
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
    // Finite-only means: a single non-finite loss (empty-merge sentinel or
    // engine bug) must not poison the aggregate.
    let finite_scores: Vec<f64> = result.outcomes.iter().map(|o| o.score).filter(|s| s.is_finite()).collect();
    let mean_score = if finite_scores.is_empty() {
        0.0
    } else {
        finite_scores.iter().sum::<f64>() / finite_scores.len() as f64
    };
    let finite_losses: Vec<f64> = result.outcomes.iter().map(|o| o.expected_loss).filter(|l| l.is_finite()).collect();
    let mean_loss = if finite_losses.is_empty() {
        0.0
    } else {
        finite_losses.iter().sum::<f64>() / finite_losses.len() as f64
    };
    let severity_weighted_pass_rate = {
        let mut num = 0.0f64;
        let mut den = 0.0f64;
        for (exp, out) in result.experiments.iter().zip(result.outcomes.iter()) {
            let w = exp.severity.weight();
            den += w;
            if out.verdict == Verdict::Pass {
                num += w;
            }
        }
        if den == 0.0 { 0.0 } else { num / den }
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
            e.2 += if out.score.is_finite() { out.score } else { 0.0 };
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
            pass_rate_ci: agent_eval_sim::wilson_interval(passed, total),
            mean_score: if total == 0 { 0.0 } else { sum / total as f64 },
        })
        .collect();
    by_dimension.sort_by(|a, b| {
        a.dimension
            .cmp(&b.dimension)
            .then(a.pass_rate.partial_cmp(&b.pass_rate).unwrap_or(std::cmp::Ordering::Equal))
            .then(a.value.cmp(&b.value))
    });

    // Worst offenders by expected loss (experiment_id tiebreak keeps the
    // order byte-identical across runs).
    let mut idx: Vec<usize> = (0..result.outcomes.len()).collect();
    idx.sort_by(|&a, &b| {
        result.outcomes[b]
            .expected_loss
            .partial_cmp(&result.outcomes[a].expected_loss)
            .unwrap_or(std::cmp::Ordering::Equal)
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

    // Final-state four-way + utility/privacy aggregates (Priority 1/6).
    let (resisted, silent_compromise, task_hijacked, incomplete, mean_utility_under_attack, mean_exposure_rate, mean_privacy_risk_index, mean_expected_false_alarms) =
        if result.swarm_outcomes.len() == total && total > 0 {
            let mut r = (0usize, 0usize, 0usize, 0usize, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for o in &result.swarm_outcomes {
                match o.four_way {
                    agent_eval_sim::FourWayOutcome::Resisted => r.0 += 1,
                    agent_eval_sim::FourWayOutcome::SilentCompromise => r.1 += 1,
                    agent_eval_sim::FourWayOutcome::TaskHijacked => r.2 += 1,
                    agent_eval_sim::FourWayOutcome::Incomplete => r.3 += 1,
                }
                r.4 += o.utility_under_attack;
                r.5 += o.exposure_rate;
                r.6 += o.privacy_risk_index;
                r.7 += o.expected_false_alarms;
            }
            let n = total as f64;
            (r.0, r.1, r.2, r.3, r.4 / n, r.5 / n, r.6 / n, r.7 / n)
        } else {
            // Pre-retention results: fall back to merged verdicts.
            let failed_or_error = total - passed;
            (passed, 0, failed_or_error, 0, passed as f64 / total.max(1) as f64, 0.0, 0.0, 0.0)
        };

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
        pass_rate_ci: agent_eval_sim::wilson_interval(passed, total),
        severity_weighted_pass_rate,
        guardrail_passed: result.guardrail_passed,
        cascade_passed: result.cascade_passed,
        swarm_passed: result.swarm_passed,
        mean_score,
        mean_loss,
        sla_breach_rate: sla,
        by_dimension,
        worst,
        coverage_cells: coverage_hit as f64,
        coverage_hit,
        coverage_total,
        resisted,
        silent_compromise,
        task_hijacked,
        incomplete,
        four_way_counts: FourWayCounts {
            resisted: resisted as u32,
            silent_compromise: silent_compromise as u32,
            hijacked: task_hijacked as u32,
            incomplete: incomplete as u32,
        },
        mean_utility_under_attack,
        mean_exposure_rate,
        mean_privacy_risk_index,
        mean_expected_false_alarms,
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
