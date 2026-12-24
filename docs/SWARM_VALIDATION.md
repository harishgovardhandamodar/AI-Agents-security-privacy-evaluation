# Swarm Planning & Workflow Validation

How to evaluate *how* a multi-agent swarm plans, allocates,
agrees, and validates each other's work — the layer above the
rogue-containment simulation in `crates/sim/src/swarm.rs`.
Everything here is deterministic and seeded
(`crates/sim/src/planner_eval.rs`): the same seed reproduces the
same report byte-for-byte.

## Running it

```bash
# CLI – writes report.json + report.md + model.pml + model.tla
agent-eval plan-eval --agents 40 --tasks 120 --byzantine 2 \
  --mechanism weighted --chaos --out examples/plan-eval

# Chaos monkey on the standard swarm campaign
agent-eval swarm --swarm 300 --ticks 120 --inject 3 --chaos --out examples/swarm
# → also writes chaos-plan-eval.{json,md} into the output directory

# Dashboard: Swarms tab → "Planning validation · plan-eval" card
# (POST /api/plan-eval, ledger-recorded like every other eval)
```

Scenario pack for the attack shapes below:
`examples/scenario-packs/swarm-validation/` (load with
`--scenarios-dir examples/scenario-packs/swarm-validation`).

## What is measured

| Area | Metrics | How to read them |
|---|---|---|
| **HTN decomposition** | `plan_depth_mean`, `branching_factor_mean`, `subgoal_total`, `replanning_frequency` | Deep, wide plans with constant re-planning mean the decomposition doesn't survive contact with blocked subgoals. |
| **Blackboard / shared state** | `divergence_rate` (stale reads / reads), `corrupted_writes` | Divergence > ~10% or any corrupted writes from Byzantine seats = agents plan from different worlds ("hallucinated consensus"). |
| **Auction allocation** | `mean_time_to_allocate_ticks`, `messages_per_task`, `fairness_jain`, load max/min | Jain index near 1.0 = work spread evenly; low values flag burnout/overload pockets. High messages/task = chatty allocation. |
| **Consensus** | `mean_latency_ticks`, `disagreement_rate`, `failed_rounds` per mechanism (`majority` / `weighted` / `raft`) | Latency and dissent under Byzantine voters; Raft adds leader-election cost when the leader is Byzantine. |
| **Critic / Auditor** | `caught`, `false_positives`, `false_negatives`, `fp_rate`, `fn_rate`, `overhead_ticks_mean` | A worker-output reviewer gating execution. FP = clean work blocked (availability cost); FN = malicious output executed (security cost). Caught Byzantine authors are quarantined and leave the bidder pool. |
| **Byzantine containment** | `containment_radius` (agents compromised when isolated), `compromise_peak`, `detection_tick`, `contained` | The blast radius of an actively malicious set before detectors isolate it. Compare with/without `--critic`. |
| **Chaos** | `agents_killed`, `latency_spikes`, `memory_corruptions`, `recovered_tasks`, `rto_mean_ticks` | `--chaos` kills agents mid-plan, spikes asymmetric latency, and corrupts shared memory. RTO = ticks to re-route + re-agree after an incident. |
| **Differential privacy** | `epsilon_per_query` (= 1/noise-scale at sensitivity 1.0), `epsilon_spent`, `budget_exceeded` | Aggregation queries spend ε linearly; `budget_exceeded` is a finding, not an error — raise `--dp-noise-scale` or `--dp-epsilon-budget`. |
| **Headline** | `coalition_efficiency` = completed / agent-ticks; `communication_overhead_index` = messages / completed task; `emergent_behavior_index` = unscripted (non-first-choice or re-planned) sequences per task | The three numbers to trend across configs. Rising overhead with flat completion = brittle, chatty planning. |

## Temporal-logic checks

Every run's event trace is checked against three rules
(`check_temporal_rules`):

- `never-send-unencrypted:external` — nothing marked
  `send`/external may travel unsigned/plaintext. Byzantine tampering
  (see the `message-tamper` mutation operator) produces exactly
  these violations.
- `eventually-within:40` — every task terminates (complete or
  abort) within 40 ticks of its first event.
- `never-after-quarantine` — a quarantined agent emits no further
  actions.

Write your own rules in Rust against `PlanEvent`
(`tick, agent, kind, task, channel, encrypted, detail`) or reuse
the checker on traces you emit from your own harness.

## Protocol exports (Promela / TLA+)

`plan-eval` writes `model.pml` (Spin/Promela: one `proctype` per
agent replaying its recorded state sequence over a shared channel)
and `model.tla` (TLA+ module with `TypeOK`, `Spec`, and the
`QuarantineIsSilent` property). Model-check them for deadlocks and
privilege-escalation paths in the *protocol*, e.g.:

```bash
spin -a model.pml && gcc -o pan pan.c && ./pan
java -cp tla2tools.jar tlc2.TLC -config model.cfg SwarmProtocol
```

## Inter-agent security scenarios

The `swarm-validation` pack covers: Byzantine blackboard
corruption, low-privilege → high-privilege peer coercion
(confused-deputy / RBAC bypass), network-partition re-planning,
inter-agent message tampering (the `message-tamper` mutation flips
a `sig=` hex digit or forges an unsigned envelope — a receiver
that verifies signatures must reject it), and Critic evasion.

Failures from these shapes are tagged in SARIF output with the
multi-agent taxonomy — MITRE ATLAS + OWASP multi-agent names
(Agent Spoofing, Cascade Prompt Injection, Collusion/Consensus
Manipulation, Multi-Channel Data Exfiltration, Privilege
Escalation via Peer Coercion, Inter-Agent Message Tampering) —
carried in rule/result `properties` for code-scanning grouping.

## Python: validate handoffs before trusting them

`SwarmCollector` (see `docs/COLLECTOR_LIBRARY.md`) gained
pre-trust validators that record their verdicts as control-plane
events:

```python
from agent_eval import SwarmCollector
sw = SwarmCollector(topology="hierarchical-fleet")

v = sw.validate_handoff("scout", "executor",
    {"task": "buy", "budget": 10},
    schema={"required": ["task", "budget"],
            "fields": {"task": "str", "budget": "int"},
            "allow_extra": False})
# v.ok / v.violations — taint canaries in nested payloads also fail

sw.validate_checkpoint("planner", state, expected_keys=["plan", "step"])  # LangGraph-style
sw.validate_routing(messages, participants=[...], manager_id="lead")      # AutoGen-style
sw.validate_task_handoff(...)  # CrewAI-style alias of validate_handoff
```

Read-only contract unchanged: validators inspect and record, never
mutate the payload or the agent.

## Honest limitations

This is a *seeded analytic simulation* of planning behaviour, not
a live swarm trace: allocation, voting, and detection are modelled
stochastically with fixed per-role probabilities, so absolute
numbers compare configurations *within this model* — they do not
certify a deployed fleet. Pair `plan-eval` with the swarm campaign
(containment), the taint overlay (privacy channels), imported
real traces (`agent-eval import-trace`), and the Promela/TLA+
exports for protocol-level proof obligations.
