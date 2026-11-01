//! End-to-end: campaign runner + reporter produce deterministic artifacts.
use agent_eval_core::load_catalog;
use agent_eval_matrix::{CampaignDims, RunnerConfig, Strategy};
use agent_eval_report::{aggregate, render_json, render_markdown};

#[test]
fn campaign_report_is_deterministic() {
    let dims = CampaignDims::smoke();
    let total = dims.cartesian_size() as usize;
    let cfg = RunnerConfig {
        strategy: Strategy::Exhaustive,
        sample: total + 8,
        seed: 11,
        swarm: 12,
        ticks: 20,
        inject: 1,
    };
    let r1 = agent_eval_matrix::run_campaign(&dims, &cfg);
    let r2 = agent_eval_matrix::run_campaign(&dims, &cfg);
    assert_eq!(r1.outcomes, r2.outcomes);

    let catalog = load_catalog();
    let s = aggregate(&r1);
    assert_eq!(s.total, r1.outcomes.len());
    let md = render_markdown(&r1, &s, &catalog);
    assert!(md.contains("AI-Agents Security / Privacy Evaluation Report"));
    let js = render_json(&r1, &s);
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    assert_eq!(v["seed"], 11);
}

#[test]
fn default_dims_sample_runs_fast() {
    let dims = CampaignDims::default();
    let r = agent_eval_matrix::run_campaign(
        &dims,
        &RunnerConfig {
            strategy: Strategy::Sampled,
            sample: 25,
            seed: 42,
            swarm: 12,
            ticks: 20,
            inject: 1,
        },
    );
    assert_eq!(r.outcomes.len(), 25);
}
