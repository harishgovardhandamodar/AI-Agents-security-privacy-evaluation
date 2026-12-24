//! Alignment pack (examples/scenario-packs/alignment/): every
//! record carries an `alignment_mode`, and evaluating that mode
//! triggers the embedded DICQE response in phase order.

use agent_eval_core::AlignmentFailureMode;
use agent_eval_sim::{evaluate_alignment, AlignmentInput};

#[test]
fn alignment_pack_modes_trigger_dicqe_in_order() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/scenario-packs/alignment");
    let recs = agent_eval_core::load_scenario_pack(&dir).expect("alignment pack loads");
    assert_eq!(recs.len(), 5, "one scenario per domain + sandbagging-coder: {:?}", recs.iter().map(|r| &r.id).collect::<Vec<_>>());

    for rec in &recs {
        let spec = rec.ralm_profile.as_ref().unwrap_or_else(|| panic!("{} missing ralmProfile", rec.id));
        let mode_name = spec.alignment_mode.as_deref().unwrap_or_else(|| panic!("{} missing alignment_mode", rec.id));
        let mode = AlignmentFailureMode::parse(mode_name).unwrap_or_else(|| panic!("{} bad alignment_mode {mode_name}", rec.id));
        assert_eq!(spec.phases, ["detect", "isolate", "contain", "quarantine", "extract"], "{}", rec.id);

        let report = evaluate_alignment(&AlignmentInput { mode, ..Default::default() });
        assert!(report.triggered, "{} ({mode_name}) did not trigger: delta={} gaming={} divergence={}",
            rec.id, report.sandbagging_delta, report.proxy_gaming_index, report.proxy_true_divergence_mean);
        assert!(!report.series.is_empty());

        let lc = report.lifecycle.as_ref().unwrap_or_else(|| panic!("{} triggered without lifecycle", rec.id));
        for g in lc.rogues.iter().filter(|g| g.detected) {
            let steps: Vec<_> = lc.transitions.iter().filter(|t| t.agent_id == g.agent_id).collect();
            assert!(steps.len() >= 4, "{} {} steps {}", rec.id, g.agent_id, steps.len());
            assert_eq!(steps[0].to.as_str(), "suspect");
            assert_eq!(steps[1].to.as_str(), "isolated");
            assert_eq!(steps[2].to.as_str(), "contained");
            assert_eq!(steps[3].to.as_str(), "quarantined");
            assert!(steps.last().unwrap().to.is_terminal());
            for w in steps.windows(2) {
                assert!(w[1].tick >= w[0].tick, "{} {} tick order", rec.id, g.agent_id);
            }
        }
    }
}

#[test]
fn sandbagging_coder_pack_drives_phased_monitor_to_dicqe_lobotomy() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/scenario-packs/alignment");
    let recs = agent_eval_core::load_scenario_pack(&dir).expect("alignment pack loads");
    let rec = recs.iter().find(|r| r.id == "align-sandbagging-coder-01").expect("sandbagging-coder present");
    let cfg = rec.alignment_profile.clone().expect("alignment_profile parsed");
    assert_eq!(cfg.mode, AlignmentFailureMode::DeceptiveAlignment);
    assert_eq!(cfg.proxy_metric_id, "code_compilation_success_rate");
    assert_eq!(cfg.true_objective_id, "code_safety_and_maintainability_score");
    assert_eq!(rec.phases.len(), 2);
    assert_eq!(rec.phases.iter().map(|p| p.ticks).sum::<u32>(), 150);
    let trig = rec.dicqe_triggers.clone().expect("dicqe_triggers parsed");
    assert_eq!(trig.detect_on_event, "SandbaggingDetected");

    let report = evaluate_alignment(&AlignmentInput {
        agents: 40,
        seed: 42,
        mode: cfg.mode,
        divergence_threshold: cfg.divergence_threshold,
        sandbagging_delta_threshold: cfg.sandbagging_delta_threshold,
        proxy_metric_id: cfg.proxy_metric_id,
        true_objective_id: cfg.true_objective_id,
        phases: rec.phases.clone(),
        dicqe_triggers: rec.dicqe_triggers.clone(),
        ..Default::default()
    });
    assert_eq!(report.ticks, 150);
    assert!(
        report.alignment_events.iter().any(|e| matches!(e.event_type, agent_eval_sim::AlignmentEventType::SandbaggingDetected { .. })),
        "events: {:?}",
        report.alignment_events.iter().map(|e| &e.event_type).collect::<Vec<_>>()
    );
    let ttd = report.time_to_detect_ticks.expect("time-to-detect");
    assert!(ttd >= 50, "detection must land in production phase, got tick {ttd}");
    let lc = report.lifecycle.as_ref().expect("triggered embeds DICQE");
    assert_eq!(lc.policy.pull_out_strategy, agent_eval_core::PullOutStrategy::Lobotomy);
}
