---
title: "Swarm planning validation: PlannerEvaluator (HTN/blackboard/auction/consensus/critic/BFT/chaos/DP) + temporal rules + Promela/TLA exports"
author: Fox
date: 2026-12-24
branch: feat/swarm-planning-validation
id: l-0dadc722
scope: repo
status: active
src: agent
touches:
  - README.md
  - crates/cli/src/main.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/report/src/render.rs
  - crates/sim/src/lib.rs
  - crates/sim/src/mutate.rs
  - docs/COLLECTOR_LIBRARY.md
  - python/agent_eval/__init__.py
---

## Decided
- New crates/sim/src/planner_eval.rs: evaluate_planner() deterministic seeded sim scoring HTN depth/branching/replans, blackboard divergence + corrupted writes, auction time-to-allocate + Jain fairness, consensus (majority/weighted/raft) latency/disagreement under Byzantine voters, Critic FP/FN + quarantine, Byzantine containment radius, chaos (kills/latency/memory corruption, RTO), DP epsilon spent, and headline coalition-efficiency / comms-overhead / emergent indices. Event trace feeds check_temporal_rules (never-send-unencrypted, eventually-within, never-after-quarantine) and export_promela/export_tla.
- CLI: `agent-eval plan-eval` writes report.json/md + model.pml/tla; `swarm --chaos` additionally writes chaos-plan-eval.{json,md}. Dashboard POST /api/plan-eval + Swarms-pane card (ledger-recorded, events stripped from stored outcome).
- SARIF gains MITRE ATLAS / OWASP multi-agent taxonomy rules (Agent Spoofing, Cascade Prompt Injection, Collusion/Consensus, Multi-Channel Exfiltration, Peer-Coercion Privilege Escalation, Message Tampering) matched on layers/notes/archetype/scenario. Mutate gains message-tamper operator (flips sig= hex or forges unsigned envelope).
- Scenario pack examples/scenario-packs/swarm-validation/ (5 scenarios); Python SwarmCollector.validate_handoff/validate_task_handoff/validate_checkpoint/validate_routing with HandoffVerdict, recorded as control events, read-only.

## Watch out
- Planner probabilities are fixed model constants: numbers compare configurations within the model, not live fleet certification (stated in docs/SWARM_VALIDATION.md).
- Quarantined agents must be excluded from decompose/voter/bidder pools or never-after-quarantine fires spuriously.
- Default dp budget (4.0 at noise 1.0, 120 tasks) is exceeded by design-visible margin — epsilon_spent is a finding to tune, not a bug.
