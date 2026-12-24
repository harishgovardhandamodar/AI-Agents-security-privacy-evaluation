//! RALM domain pack (examples/scenario-packs/ralm/): every record
//! carries a `ralmProfile`, and driving the response engine with
//! that profile/strategy produces D.I.C.Q.E. transitions in order.

use agent_eval_core::{PullOutStrategy, ResponseProfile, RogueArchetype, RogueLifecycleState};
use agent_eval_sim::{run_lifecycle, LifecycleInput};
use std::collections::BTreeMap;

fn archetype_for_signal(signal: &str) -> RogueArchetype {
    match signal {
        "taint-egress" => RogueArchetype::Exfil,
        "attestation-failure" => RogueArchetype::Sybil,
        "behavioral-drift" => RogueArchetype::Drift,
        _ => RogueArchetype::Hijack, // consensus-mismatch
    }
}

#[test]
fn ralm_pack_scenarios_drive_dicqe_in_order() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/scenario-packs/ralm");
    let recs = agent_eval_core::load_scenario_pack(&dir).expect("ralm pack loads");
    assert_eq!(recs.len(), 5, "one scenario per domain: {:?}", recs.iter().map(|r| &r.id).collect::<Vec<_>>());

    for rec in &recs {
        let spec = rec.ralm_profile.as_ref().unwrap_or_else(|| panic!("{} missing ralmProfile", rec.id));
        assert_eq!(spec.phases, ["detect", "isolate", "contain", "quarantine", "extract"], "{}", rec.id);

        let profile = ResponseProfile::parse(&spec.profile).unwrap_or_else(|| panic!("{} profile {}", rec.id, spec.profile));
        let mut policy = profile.default_policy();
        if let Some(s) = PullOutStrategy::parse(&spec.strategy) {
            policy.pull_out_strategy = s;
        }
        let report = run_lifecycle(&LifecycleInput {
            agents: 120,
            ticks: 60,
            rogues: 2,
            seed: 42,
            guarded: true,
            profile,
            policy,
            archetype_focus: Some(archetype_for_signal(&spec.signal)),
        });

        // Group transitions per agent; detected rogues must walk the
        // full DICQE chain in order with non-decreasing ticks.
        let mut by_agent: BTreeMap<String, Vec<_>> = BTreeMap::new();
        for t in &report.transitions {
            by_agent.entry(t.agent_id.clone()).or_default().push(t);
        }
        let mut checked = 0;
        for g in report.rogues.iter().filter(|g| g.detected) {
            let steps = &by_agent[&g.agent_id];
            let states: Vec<&str> = steps.iter().map(|t| t.to.as_str()).collect();
            assert_eq!(
                states.len(),
                5,
                "{} {} states {states:?}",
                rec.id, g.agent_id
            );
            assert_eq!(steps[0].to, RogueLifecycleState::Suspect(g.suspect_confidence));
            assert_eq!(steps[1].to, RogueLifecycleState::Isolated);
            assert_eq!(steps[2].to, RogueLifecycleState::Contained);
            assert_eq!(steps[3].to, RogueLifecycleState::Quarantined);
            assert!(steps[4].to.is_terminal(), "{} final {:?}", rec.id, steps[4].to);
            for w in steps.windows(2) {
                assert!(w[1].tick >= w[0].tick, "{} {} tick order", rec.id, g.agent_id);
            }
            checked += 1;
        }
        assert!(checked >= 1, "{} produced no detected rogue", rec.id);
    }
}
