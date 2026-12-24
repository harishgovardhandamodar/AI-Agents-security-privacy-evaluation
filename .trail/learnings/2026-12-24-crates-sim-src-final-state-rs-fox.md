---
title: crates/sim/src/final_state.rs FinalStateOracle four-way + multi-channel privacy; import-trace; gold
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-65eaf8d7
scope: repo
status: active
src: agent
touches:
  - crates/cli/src/main.rs
  - crates/dashboard/src/routes.rs
  - crates/matrix/src/runner.rs
  - crates/report/src/aggregate.rs
  - crates/report/src/render.rs
  - crates/sim/src/lib.rs
  - crates/sim/src/swarm.rs
  - docs/GOLD_STANDARD_ROADMAP.md
  - extensions/coding-supervisor/index.html
  - extensions/crypto-council/index.html
---

## Decided
- Priority 1: FinalStateOracle in crates/sim/src/final_state.rs inspects post-run EnvironmentState (tool DBs/memory/sinks/outputs) and reports Resisted / Silent compromise / Task hijacked / Incomplete; swarm build_outcome derives it from utility (uncompromised share at peak, task = >=0.5) x forbidden (missed/spread/channel leak/external taint). CampaignResult retains swarm_outcomes so aggregates/reports/dashboard fleet surface four-way counts + utility + exposure + privacy index + FP cost everywhere.
- Priority 2: taint expanded to per-canary (per-data-class CanarySpec + TaintSpec.extra_canaries) multi-channel scoring: inter-agent sharing, shared-memory write/read, tool-call/tool-response, log, generated-file, final-output channels with separate RNG streams; aggregate exposure rate + weighted privacy risk index on SwarmOutcome/TaintOutcome. Dashboard fleet plants spec-derived canaries (primary + per-data-class).
- Priority 3/4: `agent-eval import-trace --format agentdojo|asb|jsonl` normalizes external traces into EnvironmentState, re-scores with the oracle, writes ledger-ready normalized.jsonl + import-report.json (docs/IMPORT_TRACES.md). AgentDojo is the adapter entry; ASB/InjecAgent map through the same normalized shape.
- Priority 5: StagedSpec phases (foothold/escalate/lateral/exfil multipliers) + persistent_memory defeating MemoryScrub in simulate_fleet, run_swarm_staged_full, example pack examples/scenario-packs/staged-attacks.json.
- Priority 7: `agent-eval gold` one-command curated smoke matrix emitting md/json/html + SARIF + OTEL + fail bundles with four-way + cassette summary.

## Watch out
- Campaign (non-dashboard) swarm outcomes carry no taint spec, so channel exposure is 0 there by design; four-way forbidden still derives from missed/spread. Dashboard fleet plants canaries, so its exposure is real.
- parse_scenarios envelope trap (see earlier learning) also applies to import-trace whole-file JSON: handled by accepting arrays, {traces/tasks/records/items/data}, or JSONL lines.
