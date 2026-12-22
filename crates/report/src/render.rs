//! Renderers: Markdown / JSON / single-file HTML.
use crate::aggregate::Summary;
use agent_eval_core::CatalogSnapshot;
use agent_eval_matrix::CampaignResult;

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
        "coverage": result.coverage,
        "outcomes": result.outcomes,
        "experiments": result.experiments,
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
<div class=cards><p>catalog live={} seed={}</p></div></div>\
<pre>{}</pre></body></html>",
        summary.total,
        summary.pass_rate * 100.0,
        summary.mean_score,
        summary.sla_breach_rate * 100.0,
        catalog.live,
        result.seed,
        esc
    )
}
