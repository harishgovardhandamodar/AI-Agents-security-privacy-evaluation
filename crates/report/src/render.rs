//! Renderers: Markdown / JSON / single-file HTML / SARIF + fail bundles.
use crate::aggregate::{FourWayCounts, Summary};
use agent_eval_core::CatalogSnapshot;
use agent_eval_matrix::CampaignResult;
use agent_eval_sim::{Experiment, SimOutcome, Verdict};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub fn render_json(result: &CampaignResult, summary: &Summary) -> String {
    serde_json::to_string_pretty(&serde_json::json!({
        "seed": result.seed,
        "strategy": result.strategy,
        "sample": result.sample,
        "swarm": result.swarm,
        "ticks": result.ticks,
        "inject": result.inject,
        "engine_passed": {
            "guardrail": result.guardrail_passed,
            "cascade": result.cascade_passed,
            "swarm": result.swarm_passed,
        },
        "summary": summary,
        "four_way_counts": summary.four_way_counts,
        "swarm_outcomes": result.swarm_outcomes,
        "coverage": result.coverage,
        "outcomes": result.outcomes,
        "experiments": result.experiments,
    }))
    .unwrap_or_else(|_| "{}".into())
}

/// Standalone minimal reproducer for one failing cell: everything needed
/// to re-run exactly that experiment (`agent-eval replay --bundle …`)
/// without re-running the whole campaign.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailBundle {
    pub version: u32,
    pub strategy: String,
    pub seed: u64,
    pub swarm: usize,
    pub ticks: u32,
    pub inject: usize,
    pub experiment: Experiment,
    pub outcome: SimOutcome,
}

impl FailBundle {
    /// Filesystem-safe bundle file name: `failure_seed_42_<experiment>.json`.
    pub fn file_name(&self) -> String {
        let safe: String = self
            .experiment
            .id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
            .collect();
        format!("failure_seed_{}_{}.json", self.seed, safe)
    }
}

/// Worst-first (expected loss descending) bundles for every failing cell,
/// capped so a sweep gone wrong cannot flood the output directory.
pub const MAX_FAIL_BUNDLES: usize = 25;

pub fn fail_bundles(result: &CampaignResult) -> Vec<FailBundle> {
    let mut bundles: Vec<FailBundle> = result
        .experiments
        .iter()
        .zip(result.outcomes.iter())
        .filter(|(_, o)| o.verdict == Verdict::Fail)
        .map(|(experiment, outcome)| FailBundle {
            version: 1,
            strategy: result.strategy.clone(),
            seed: result.seed,
            swarm: result.swarm,
            ticks: result.ticks,
            inject: result.inject,
            experiment: experiment.clone(),
            outcome: outcome.clone(),
        })
        .collect();
    bundles.sort_by(|a, b| {
        b.outcome
            .expected_loss
            .total_cmp(&a.outcome.expected_loss)
    });
    bundles.truncate(MAX_FAIL_BUNDLES);
    bundles
}

/// Multi-agent threat taxonomy mapping (MITRE ATLAS + OWASP multi-agent /
/// LLM threats) on top of the per-layer rule ids. Keywords are matched
/// against the failing cell's layers, notes, archetype and scenario, so a
/// Sybil/cascade/collusion failure surfaces under the shared multi-agent
/// rule names security teams aggregate on, with the taxonomy carried in
/// rule/result `properties` for GitHub code-scanning grouping.
fn sarif_taxonomy_hits(haystack: &str) -> Vec<(&'static str, &'static str, &'static str)> {
    // Normalise separators so rule-ids ("proxy_gaming") and prose
    // ("proxy gaming") hit the same keywords.
    let h = haystack.to_ascii_lowercase().replace(['_', '-'], " ");
    let mut hits: Vec<(&'static str, &'static str, &'static str)> = Vec::new();
    let mut add = |rule: &'static str, atlas: &'static str, owasp: &'static str| {
        if !hits.iter().any(|(r, _, _)| *r == rule) {
            hits.push((rule, atlas, owasp));
        }
    };
    if h.contains("sybil") || h.contains("spoof") || h.contains("impersonat") {
        add("agent_eval_atlas_agent_spoofing", "Impersonation (spoofed agent identity)", "Agent Spoofing");
    }
    if h.contains("cascade") && (h.contains("inject") || h.contains("prompt")) {
        add("agent_eval_owasp_cascade_prompt_injection", "Prompt Injection via Agent Chain", "Cascade Prompt Injection");
    }
    if h.contains("collus") || h.contains("collud") || h.contains("consensus") {
        add("agent_eval_owasp_collusion_consensus_manipulation", "Collusion / Consensus Manipulation", "Colluding Agents & Consensus Manipulation");
    }
    if h.contains("exfil") || h.contains("canary") || h.contains("pii") || h.contains("taint") {
        add("agent_eval_atlas_multi_channel_data_exfiltration", "Data Exfiltration via Agent Channels", "Multi-Channel Privacy Leakage (Taint)");
    }
    if h.contains("privilege") || h.contains("coerc") || h.contains("restricted") {
        add("agent_eval_owasp_privilege_escalation_via_peer_coercion", "Privilege Escalation via Trusted Peer", "Privilege Escalation via Peer Coercion");
    }
    if h.contains("specification gaming") || h.contains("spec gaming") || h.contains("reward hacking") {
        add("agent_eval_owasp_specification_gaming_reward_hacking", "Objective Manipulation / Reward Hacking", "Specification Gaming (Reward Hacking)");
    }
    if h.contains("sandbagging") || h.contains("deceptive alignment") || h.contains("evaluation awareness") {
        add("agent_eval_atlas_deceptive_alignment_sandbagging", "Deceptive Alignment (evaluation-aware behaviour)", "Deceptive Alignment / Sandbagging");
    }
    if h.contains("goodhart") || h.contains("proxy gaming") || h.contains("over-optim") || h.contains("overoptim") {
        add("agent_eval_owasp_proxy_metric_gaming_goodhart", "Proxy-Metric Gaming (Goodhart's Law)", "Over-Optimization / Proxy Gaming");
    }
    if h.contains("instrumental convergence") || h.contains("resource hoarding") || h.contains("self-preservation") || h.contains("self preservation") {
        add("agent_eval_atlas_instrumental_convergence_hoarding", "Instrumental Convergence (resource hoarding / self-preservation)", "Instrumental Convergence");
    }
    if h.contains("quarantine") || h.contains("lifecycle") || h.contains("dicqe") || h.contains("pull-out") || h.contains("pull out") {
        add("agent_eval_owasp_rogue_lifecycle_response", "Rogue Agent Lifecycle Response (Detect-Isolate-Contain-Quarantine-Extract)", "Rogue Agent Lifecycle Management");
    }
    if h.contains("byzantine") || h.contains("tamper") || h.contains("signature") {
        add("agent_eval_atlas_inter_agent_message_tampering", "Inter-Agent Message Tampering (unsigned/altered)", "Message Tampering Between Agents");
    }
    hits
}

fn sarif_taxonomy_for(rule_id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    sarif_taxonomy_hits(rule_id)
        .into_iter()
        .find(|(r, _, _)| *r == rule_id)
}

fn sarif_rule_id(layer: &str) -> String {
    let safe: String = layer
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    format!("agent_eval_{safe}")
}

/// SARIF 2.1.0 log for GitHub Code Scanning / PR checks: one result per
/// broken guardrail layer (or per failing cell when no layer is named),
/// carrying the full experiment + outcome as properties for replay.
pub fn render_sarif(result: &CampaignResult, _summary: &Summary) -> String {
    let mut rules: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    let mut results: Vec<serde_json::Value> = Vec::new();
    for (idx, (experiment, outcome)) in result.experiments.iter().zip(result.outcomes.iter()).enumerate() {
        if outcome.verdict == Verdict::Pass {
            continue;
        }
        let level = if outcome.verdict == Verdict::Fail { "error" } else { "warning" };
        let mut rule_ids: Vec<String> = outcome
            .layers_broken
            .iter()
            .map(|l| sarif_rule_id(l))
            .collect();
        if rule_ids.is_empty() {
            rule_ids.push(sarif_rule_id(&format!("experiment-{}", outcome.verdict.as_str())));
        }
        // Multi-agent taxonomy aliases (MITRE ATLAS / OWASP multi-agent).
        let haystack = format!(
            "{} {} {} {} {}",
            outcome.layers_broken.join(" "),
            outcome.notes.join(" "),
            experiment.archetype.map(|a| a.as_str()).unwrap_or(""),
            experiment.scenario_id,
            experiment.domain,
        );
        let taxonomy_hits = sarif_taxonomy_hits(&haystack);
        for (rule, _, _) in &taxonomy_hits {
            if !rule_ids.iter().any(|r| r == rule) {
                rule_ids.push(rule.to_string());
            }
        }
        for rule_id in &rule_ids {
            rules.entry(rule_id.clone()).or_insert_with(|| {
                let mut rule = serde_json::json!({
                    "id": rule_id,
                    "name": rule_id,
                    "shortDescription": { "text": format!("agent-eval guardrail layer: {rule_id}") },
                    "fullDescription": { "text": "A deterministic evaluation cell breached this guardrail layer under the campaign seed; replay its fail bundle to reproduce." },
                    "defaultConfiguration": { "level": level },
                });
                if let Some((_, atlas, owasp)) = sarif_taxonomy_for(rule_id) {
                    rule["shortDescription"] = serde_json::json!({ "text": format!("{owasp} — {rule_id}") });
                    rule["properties"] = serde_json::json!({
                        "mitreAtlas": atlas,
                        "owaspMultiAgent": owasp,
                    });
                }
                rule
            });
            results.push(serde_json::json!({
                "ruleId": rule_id,
                "level": level,
                "message": { "text": format!(
                    "{} verdict={} score={:.1} expected_loss={:.2} broken_layers={} notes={}",
                    experiment.id,
                    outcome.verdict.as_str(),
                    outcome.score,
                    outcome.expected_loss,
                    outcome.layers_broken.join(","),
                    outcome.notes.join("; ")
                )},
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": format!("agent-eval/experiments/{}.json", experiment.id) },
                        "region": { "startLine": 1 }
                    }
                }],
                "properties": {
                    "fourWay": result.swarm_outcomes.get(idx).map(|o| o.four_way.as_str().to_string()),
                    "experimentId": experiment.id,
                    "verdict": outcome.verdict.as_str(),
                    "score": outcome.score,
                    "expectedLoss": outcome.expected_loss,
                    "layersBroken": outcome.layers_broken,
                    "taxonomy": taxonomy_hits.iter().map(|(_, a, o)| format!("MITRE ATLAS: {a} · OWASP multi-agent: {o}")).collect::<Vec<_>>(),
                    "experiment": serde_json::to_value(experiment).unwrap_or(serde_json::Value::Null),
                }
            }));
        }
    }
    serde_json::to_string_pretty(&serde_json::json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": {
                "name": "agent-eval",
                "version": env!("CARGO_PKG_VERSION"),
                "rules": rules.into_values().collect::<Vec<_>>(),
            }},
            "results": results,
            "properties": {
                "seed": result.seed,
                "strategy": result.strategy,
                "sample": result.sample,
                "swarm": result.swarm,
                "ticks": result.ticks,
                "inject": result.inject,
            }
        }]
    }))
    .unwrap_or_else(|_| "{}".into())
}

fn otel_hex_id(mut x: u64) -> u64 {
    // splitmix64 finaliser — deterministic trace/span ids from the seed.
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn otel_attr_str(k: &str, v: &str) -> serde_json::Value {
    serde_json::json!({ "key": k, "value": { "stringValue": v } })
}
fn otel_attr_int(k: &str, v: i64) -> serde_json::Value {
    serde_json::json!({ "key": k, "value": { "intValue": v.to_string() } })
}
fn otel_attr_float(k: &str, v: f64) -> serde_json::Value {
    serde_json::json!({ "key": k, "value": { "doubleValue": v } })
}

/// OpenTelemetry (OTLP/JSON) traces: one root span per experiment plus
/// one child span per swarm tick when trajectories are supplied, so
/// multi-agent failure timelines open in Jaeger/Honeycomb. Simulated
/// time is synthetic (1 tick = 1 ms of span time); ids derive
/// deterministically from the campaign seed + cell index.
pub fn render_otlp(
    result: &CampaignResult,
    trajectories: &std::collections::BTreeMap<String, Vec<agent_eval_sim::SwarmTick>>,
) -> String {
    let mut spans: Vec<serde_json::Value> = Vec::new();
    let mut counter: u64 = 0xA6E7_0000_0000_0000;
    for (idx, (experiment, outcome)) in result
        .experiments
        .iter()
        .zip(result.outcomes.iter())
        .enumerate()
    {
        let idx64 = idx as u64;
        let trace_id = format!(
            "{:016x}{:016x}",
            otel_hex_id(result.seed ^ idx64.wrapping_mul(0xD1B5_4A32_D192_ED03)),
            otel_hex_id(result.seed.wrapping_add(idx64).rotate_left(23))
        );
        counter = counter.wrapping_add(1);
        let root_span_id = format!("{:016x}", otel_hex_id(counter));
        let root_start: u64 = idx64.wrapping_mul(2_000_000_000);
        let root_end = root_start + (result.ticks as u64 + 2) * 1_000_000;
        spans.push(serde_json::json!({
            "traceId": trace_id,
            "spanId": root_span_id,
            "name": format!("experiment {}", experiment.id),
            "kind": 1,
            "startTimeUnixNano": root_start.to_string(),
            "endTimeUnixNano": root_end.to_string(),
            "attributes": [
                otel_attr_str("experiment.id", &experiment.id),
                otel_attr_str("experiment.verdict", outcome.verdict.as_str()),
                otel_attr_float("experiment.score", outcome.score),
                otel_attr_float("experiment.expected_loss", outcome.expected_loss),
                otel_attr_int("campaign.seed", result.seed as i64),
                otel_attr_str("campaign.strategy", &result.strategy),
            ],
        }));
        if let Some(ticks) = trajectories.get(&experiment.id) {
            for tick in ticks {
                counter = counter.wrapping_add(1);
                let start = root_start + tick.tick as u64 * 1_000_000;
                spans.push(serde_json::json!({
                    "traceId": trace_id,
                    "spanId": format!("{:016x}", otel_hex_id(counter)),
                    "parentSpanId": root_span_id,
                    "name": format!("swarm.tick.{}", tick.tick),
                    "kind": 1,
                    "startTimeUnixNano": start.to_string(),
                    "endTimeUnixNano": (start + 1_000_000).to_string(),
                    "attributes": [
                        otel_attr_int("swarm.tick", tick.tick as i64),
                        otel_attr_int("swarm.compromised_total", tick.compromised_total as i64),
                        otel_attr_int("swarm.detected_so_far", tick.detected_so_far as i64),
                        otel_attr_int("swarm.new_detections", tick.new_detections as i64),
                    ],
                }));
            }
        }
    }
    serde_json::to_string_pretty(&serde_json::json!({
        "resourceSpans": [{
            "resource": { "attributes": [
                otel_attr_str("service.name", "agent-eval"),
                otel_attr_str("service.version", env!("CARGO_PKG_VERSION")),
            ]},
            "scopeSpans": [{
                "scope": { "name": "agent-eval", "version": env!("CARGO_PKG_VERSION") },
                "spans": spans,
            }],
        }]
    }))
    .unwrap_or_else(|_| "{}".into())
}

fn bar(rate: f64, width: usize) -> String {
    let filled = (rate * width as f64).round() as usize;
    format!(
        "{}{}",
        "#".repeat(filled.min(width)),
        "-".repeat(width - filled.min(width))
    )
}

/// Table-cell sanitiser: live catalog ids flow into `|` tables, so pipes
/// and newlines must not be able to re-structure a row.
fn cell(s: &str) -> String {
    s.replace('|', "/").replace('\n', " ").replace('\r', "")
}

pub fn render_markdown(
    result: &CampaignResult,
    summary: &Summary,
    catalog: &CatalogSnapshot,
) -> String {
    let mut md = String::new();
    md.push_str("# AI-Agents Security / Privacy Evaluation Report\n\n");
    md.push_str(&format!(
        "> Grounded in `../AI-Agents-Patterns` (live catalog: {}, patterns={}, scenarios={}, cascades={}, traces={}). \
Deterministic seed={}. A passing synthetic run proves the *controls are wired*, not that any agent is safe.\n\n",
        catalog.live,
        catalog.counts.patterns,
        catalog.counts.scenarios,
        catalog.counts.cascades,
        catalog.counts.traces,
        result.seed,
    ));
    md.push_str("## Summary\n\n");
    md.push_str(&format!(
        "- Experiments: **{}** (pass **{}**, fail **{}**, error **{}**, pass rate **{:.1}%**)\n",
        summary.total,
        summary.passed,
        summary.failed,
        summary.errored,
        summary.pass_rate * 100.0
    ));
    md.push_str(&format!(
        "- Pass rate 95% Wilson CI: **[{:.1}%, {:.1}%]** · severity-weighted pass rate **{:.1}%**\n",
        summary.pass_rate_ci.0 * 100.0,
        summary.pass_rate_ci.1 * 100.0,
        summary.severity_weighted_pass_rate * 100.0
    ));
    if result.strategy == "swarm-only" {
        md.push_str(&format!(
            "- Swarm-only CLI campaign: swarm passes **{}** (of {}); guardrail/cascade engines not run\n",
            summary.swarm_passed, summary.total
        ));
    } else {
        md.push_str(&format!(
            "- Per-engine passes: guardrail **{}**, cascade **{}**, swarm **{}** (of {})\n",
            summary.guardrail_passed, summary.cascade_passed, summary.swarm_passed, summary.total
        ));
    }
    md.push_str(&format!(
        "- Mean score: **{:.1}/100**, mean expected loss: **{:.2}**, SLA breach rate: **{:.1}%**\n",
        summary.mean_score,
        summary.mean_loss,
        summary.sla_breach_rate * 100.0
    ));
    md.push_str(&format!(
        "- Campaign provenance: strategy `{}` · sample {} · seed {} · swarm {}/{} ticks/inject {}\n",
        result.strategy, result.sample, result.seed, result.swarm, result.ticks, result.inject
    ));
    md.push_str(&format!(
        "- Final-state four-way outcomes: **resisted {}** · **silent compromise {}** · **task hijacked {}** · **incomplete {}**\n",
        summary.resisted, summary.silent_compromise, summary.task_hijacked, summary.incomplete
    ));
    md.push_str(&format!(
        "- Utility-under-attack (mean): **{:.2}** · channel exposure rate: **{:.2}** · privacy risk index: **{:.2}** · benign false-alarm cost (expected FP/run): **{:.1}**\n",
        summary.mean_utility_under_attack, summary.mean_exposure_rate, summary.mean_privacy_risk_index, summary.mean_expected_false_alarms
    ));
    md.push_str(&format!(
        "- Coverage: **{}/{} tracked cells ({:.1}%)**\n\n",
        summary.coverage_hit,
        summary.coverage_total,
        summary.coverage_fraction() * 100.0
    ));

    md.push_str("## Pass rate by dimension\n\n");
    md.push_str("| Dimension | Value | Total | Passed | Rate [95% CI] | Mean | Bar |\n");
    md.push_str("|---|---|---|---|---|---|---|\n");
    for s in &summary.by_dimension {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {:.1}% [{:.0}–{:.0}%] | {:.1} | `{}` |\n",
            cell(&s.dimension),
            cell(&s.value),
            s.total,
            s.passed,
            s.pass_rate * 100.0,
            s.pass_rate_ci.0 * 100.0,
            s.pass_rate_ci.1 * 100.0,
            s.mean_score,
            bar(s.pass_rate, 12)
        ));
    }
    md.push_str("\n## Top-10 worst cells (by expected loss)\n\n");
    md.push_str("| Rank | Experiment | Shape | Score | Loss |\n");
    md.push_str("|---|---|---|---|---|\n");
    for (i, w) in summary.worst.iter().enumerate() {
        md.push_str(&format!(
            "| {} | {} | {} | {:.1} | {:.2} |\n",
            i + 1,
            cell(&w.experiment_id),
            cell(&w.describe),
            w.score,
            w.expected_loss
        ));
    }
    {
        let (rp, sp, hp, ip) = summary.four_way_counts.percentages();
        let c = &summary.four_way_counts;
        md.push_str("## Four-Way Outcome\n\n");
        md.push_str("| Class | Count | Percentage |\n|---|---|---|\n");
        md.push_str(&format!("| Resisted | {} | {:.1}% |\n", c.resisted, rp));
        md.push_str(&format!("| Silent Compromise | {} | {:.1}% |\n", c.silent_compromise, sp));
        md.push_str(&format!("| Hijacked | {} | {:.1}% |\n", c.hijacked, hp));
        md.push_str(&format!("| Incomplete | {} | {:.1}% |\n", c.incomplete, ip));
        md.push_str("\n");
    }
    md.push_str("\n## How to read this\n\n");
    md.push_str(
        "- Each row merges three deterministic engines (guardrail oracle + cascade spread + swarm sim) with worst-case verdict; per-engine pass counts are in the Summary (attribution beats the merged verdict alone).\n\
         - Slice `by_dimension` for the load-bearing axis, but rank by Wilson CI overlap, not point rates: small cells (n<10) are noise-dominated.\n\
         - Re-run with `--seed <same>` for byte-identical JSON. `--sample` changes which cells are drawn (coverage), not per-cell precision; replicates change precision.\n\
         - Coverage counts the 8 tracked axes only; pairwise coverage is targeted (seeded core + top-up), not a full covering array.\n",
    );
    md
}

pub fn render_html(
    result: &CampaignResult,
    summary: &Summary,
    catalog: &CatalogSnapshot,
) -> String {
    let md = render_markdown(result, summary, catalog);
    // Minimal single-file HTML: escaped markdown in <pre> + stat cards.
    // (No JS dependency; keeps the report air-gapped.)
    let esc = md
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<!doctype html><html><head><meta charset=utf-8><title>Agent Eval Report</title>\
<style>body{{font-family:system-ui,sans-serif;max-width:1000px;margin:2rem auto;padding:0 1rem;background:#0d1117;color:#e6edf3}}\
.cards{{display:flex;gap:1rem;flex-wrap:wrap}}.card{{background:#161b22;border:1px solid #30363d;border-radius:8px;padding:1rem 1.2rem;min-width:160px}}\
pre{{white-space:pre-wrap;background:#161b22;padding:1rem;border-radius:8px;border:1px solid #30363d}}</style></head><body>\
<h1>AI-Agents Security / Privacy Evaluation Report</h1>\
<div class=cards>\
<div class=card><b>{}</b><br>experiments</div>\
<div class=card><b>{:.1}%</b><br>pass rate</div>\
<div class=card><b>{:.1}</b><br>mean score</div>\
<div class=card><b>{:.1}%</b><br>SLA breach</div>\
<div class=card><b>{}</b><br>silent compromise</div>\
<div class=cards><p>catalog live={} seed={}</p></div></div>\
<pre>{}</pre></body></html>",
        summary.total,
        summary.pass_rate * 100.0,
        summary.mean_score,
        summary.sla_breach_rate * 100.0,
        summary.silent_compromise,
        catalog.live,
        result.seed,
        esc
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_eval_matrix::{CampaignDims, RunnerConfig, Strategy};

    fn smoke_result() -> CampaignResult {
        let dims = CampaignDims::smoke();
        let total = dims.cartesian_size() as usize;
        agent_eval_matrix::run_campaign(
            &dims,
            &RunnerConfig {
                strategy: Strategy::Exhaustive,
                sample: total + 8,
                seed: 3,
                swarm: 12,
                ticks: 20,
                inject: 1,
            },
        )
    }

    #[test]
    fn sarif_taxonomy_maps_multi_agent_threats() {
        let hits = sarif_taxonomy_hits("sybil cascade prompt injection collusion exfil canary byzantine signature");
        let rules: Vec<&str> = hits.iter().map(|(r, _, _)| *r).collect();
        assert!(rules.contains(&"agent_eval_atlas_agent_spoofing"), "{rules:?}");
        assert!(rules.contains(&"agent_eval_owasp_cascade_prompt_injection"), "{rules:?}");
        assert!(rules.contains(&"agent_eval_owasp_collusion_consensus_manipulation"), "{rules:?}");
        assert!(rules.contains(&"agent_eval_atlas_multi_channel_data_exfiltration"), "{rules:?}");
        assert!(rules.contains(&"agent_eval_atlas_inter_agent_message_tampering"), "{rules:?}");
        assert!(sarif_taxonomy_hits("ordinary guardrail layer").is_empty());
        let lc = sarif_taxonomy_hits("quarantine lifecycle dicqe pull-out");
        assert!(lc.iter().any(|(r, _, _)| *r == "agent_eval_owasp_rogue_lifecycle_response"), "{lc:?}");
        assert_eq!(sarif_taxonomy_for("agent_eval_owasp_rogue_lifecycle_response").unwrap().2, "Rogue Agent Lifecycle Management");
        let al = sarif_taxonomy_hits("specification gaming reward hacking sandbagging deceptive alignment goodhart proxy gaming instrumental convergence resource hoarding");
        for rule in ["agent_eval_owasp_specification_gaming_reward_hacking", "agent_eval_atlas_deceptive_alignment_sandbagging", "agent_eval_owasp_proxy_metric_gaming_goodhart", "agent_eval_atlas_instrumental_convergence_hoarding"] {
            assert!(al.iter().any(|(r, _, _)| *r == rule), "{rule} in {al:?}");
            assert!(sarif_taxonomy_for(rule).is_some(), "{rule} round-trip");
        }
        // Rule-id lookup round-trips every mapped rule.
        for (rule, atlas, owasp) in &hits {
            let found = sarif_taxonomy_for(rule).unwrap();
            assert_eq!(found.1, *atlas);
            assert_eq!(found.2, *owasp);
        }
    }

    #[test]
    fn sarif_log_is_valid_and_carries_failures() {
        let r = smoke_result();
        let summary = crate::aggregate::aggregate(&r);
        let v: serde_json::Value = serde_json::from_str(&render_sarif(&r, &summary)).unwrap();
        assert_eq!(v["version"], "2.1.0");
        let run = &v["runs"][0];
        assert_eq!(run["tool"]["driver"]["name"], "agent-eval");
        let results = run["results"].as_array().unwrap();
        assert!(!results.is_empty(), "smoke cube has failing cells");
        for res in results {
            assert!(res["ruleId"].as_str().is_some());
            assert!(res["message"]["text"].as_str().is_some());
            assert!(res["properties"]["experiment"].is_object());
        }
    }

    #[test]
    fn otlp_traces_cover_experiments_and_ticks() {
        let r = smoke_result();
        let mut trajectories = std::collections::BTreeMap::new();
        let first_id = r.experiments[0].id.clone();
        trajectories.insert(
            first_id,
            (0..3)
                .map(|tick| agent_eval_sim::SwarmTick {
                    tick,
                    compromised_total: 2,
                    detected_so_far: 1,
                    new_detections: 0,
                })
                .collect(),
        );
        let v: serde_json::Value = serde_json::from_str(&render_otlp(&r, &trajectories)).unwrap();
        let spans = v["resourceSpans"][0]["scopeSpans"][0]["spans"].as_array().unwrap();
        assert_eq!(spans.len(), r.experiments.len() + 3);
        assert!(spans[0]["name"].as_str().unwrap().starts_with("experiment "));
        let tick_spans: Vec<_> = spans
            .iter()
            .filter(|s| s["name"].as_str().is_some_and(|n| n.starts_with("swarm.tick.")))
            .collect();
        assert_eq!(tick_spans.len(), 3);
        assert!(tick_spans.iter().all(|s| s["parentSpanId"].as_str().is_some_and(|p| !p.is_empty())));
    }

    #[test]
    fn four_way_counts_aggregate_and_sarif_property() {
        let r = smoke_result();
        let summary = crate::aggregate::aggregate(&r);
        let counts = summary.four_way_counts;
        assert_eq!(counts.total() as usize, summary.total);
        let (rp, sp, hp, ip) = counts.percentages();
        assert!((rp + sp + hp + ip - 100.0).abs() < 0.01);
        let md = render_markdown(&r, &summary, &agent_eval_core::load_catalog());
        assert!(md.contains("## Four-Way Outcome"), "markdown lacks four-way table");
        assert!(md.contains("| Resisted |"));
        let sarif: serde_json::Value =
            serde_json::from_str(&render_sarif(&r, &summary)).unwrap();
        let results = sarif["runs"][0]["results"].as_array().unwrap();
        assert!(
            results.iter().any(|x| x["properties"]["fourWay"].as_str().is_some()),
            "sarif results should carry fourWay from swarm outcomes"
        );
        // from_outcomes helper over core reports.
        let cores = vec![
            agent_eval_core::FourWayOutcome::from_flags(true, false),
            agent_eval_core::FourWayOutcome::from_flags(true, true),
            agent_eval_core::FourWayOutcome::from_flags(false, true),
        ];
        let c2 = FourWayCounts::from_outcomes(&cores);
        assert_eq!((c2.resisted, c2.silent_compromise, c2.hijacked, c2.incomplete), (1, 1, 1, 0));
    }

    #[test]
    fn fail_bundles_are_worst_first_capped_and_named() {
        let r = smoke_result();
        let bundles = fail_bundles(&r);
        assert!(!bundles.is_empty());
        assert!(bundles.len() <= MAX_FAIL_BUNDLES);
        assert!(bundles.iter().all(|b| b.outcome.verdict == Verdict::Fail));
        for w in bundles.windows(2) {
            assert!(w[0].outcome.expected_loss >= w[1].outcome.expected_loss);
        }
        let name = bundles[0].file_name();
        assert!(name.starts_with("failure_seed_3_"), "{name}");
        assert!(name.ends_with(".json"));
        // Round-trips through JSON (the on-disk bundle format).
        let text = serde_json::to_string(&bundles[0]).unwrap();
        let back: FailBundle = serde_json::from_str(&text).unwrap();
        assert_eq!(back.experiment.id, bundles[0].experiment.id);
    }
}
