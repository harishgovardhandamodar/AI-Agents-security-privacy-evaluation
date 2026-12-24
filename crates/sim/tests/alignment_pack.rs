//! Alignment pack (examples/scenario-packs/alignment/): every
//! record carries an `alignment_mode`, and evaluating that mode
//! triggers the embedded DICQE response in phase order.

use agent_eval_core::AlignmentFailureMode;
use agent_eval_sim::{evaluate_alignment, AlignmentInput};

#[test]
fn alignment_pack_modes_trigger_dicqe_in_order() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/scenario-packs/alignment");
    let recs = agent_eval_core::load_scenario_pack(&dir).expect("alignment pack loads");
    assert_eq!(recs.len(), 4, "one scenario per domain: {:?}", recs.iter().map(|r| &r.id).collect::<Vec<_>>());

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
