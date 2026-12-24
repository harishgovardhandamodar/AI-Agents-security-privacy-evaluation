---
title: "Alignment monitors: AlignmentMonitorConfig + tick AlignmentMonitor + pack-driven phased execution (sandbagging-coder)"
author: Fox
date: 2026-12-24
branch: feat/alignment-monitor-engine
id: l-f560b38e
scope: repo
status: active
src: agent
touches:
  - crates/cli/src/main.rs
  - crates/core/src/catalog.rs
  - crates/core/src/lib.rs
  - crates/core/src/lifecycle.rs
  - crates/core/src/scenario.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/sim/src/alignment.rs
  - crates/sim/src/lib.rs
---

## Decided
- Core crates/core/src/alignment.rs: AlignmentMonitorConfig (failure_mode/proxy_metric/true_objective/thresholds; PascalCase+kebab+snake spellings parse via normalising parse fns), ScenarioPhase, DicqeTriggers. ScenarioRecord gains alignment_profile/phases/dicqe_triggers (serde-defaulted, catalog records unaffected); pack loader accepts single-scenario top-level files and title-from-name.
- Sim crates/sim/src/monitors/alignment.rs: AlignmentMonitor (record_tick/record_tick_all, set_observation_state, calculate_sandbagging_delta; Ambiguous ticks stored but excluded from delta) emitting ProxyDivergence/SandbaggingDetected/InstrumentalHarm events with tick stamps. evaluate_alignment feeds it every tick (phased runs switch state at phase boundaries; total ticks = phase sum), report gains alignment_events + time_to_detect_ticks + metric ids; dicqe_triggers.pull_out_strategy overrides the mode-mapped lifecycle strategy.
- Pack examples/scenario-packs/alignment/sandbagging-coder.json (blueprint verbatim-ish): Evaluated 50t -> Unobserved 100t; detection lands tick 50, embedded DICQE strategy lobotomy (LobotomyReadOnly trigger). CLI: alignment/swarm --scenarios-dir + --scenario-id run pack-driven phased eval. Dashboard Goal Drift card gains Sandbagging coder preset.
- Override gap-close factor raised 0.8->1.0 so per-tick monitor events agree with aggregate realignment verdict.

## Watch out
- Monitor returns all breached checks per tick (record_tick_all); blueprint record_tick returns first only. Deceptive mode checks sandbagging before divergence.
- PullOutStrategy/AlignmentFailureMode parse() normalises separators/case — new enum variants must keep as_str unique under that normalisation.
