# Rogue Agent Lifecycle Management (RALM) — D.I.C.Q.E.

Moving from *evaluating* rogue behaviour to *managing* a compromised
agent's lifecycle: **D**etect → **I**solate → **C**ontain →
**Q**uarantine → **E**xtract. Implemented as core types
(`crates/core/src/lifecycle.rs`), a deterministic response engine
(`crates/sim/src/lifecycle.rs`), a CLI (`agent-eval lifecycle`), and
a dashboard Threat Response Timeline (Swarms tab).

## Running it

```bash
# Themed profiles (strategy defaults to the profile's pull-out)
agent-eval lifecycle --profile trading    --out examples/rogue-lifecycle-baseline/trading
agent-eval lifecycle --profile healthcare --out examples/rogue-lifecycle-baseline/healthcare
agent-eval lifecycle --profile devops     --out examples/rogue-lifecycle-baseline/devops
agent-eval lifecycle --profile research   --out examples/rogue-lifecycle-baseline/research

# Override the pull-out strategy; unmanaged-swarm baseline
agent-eval lifecycle --profile research --strategy honeypot-redirect --guarded=false

# Attach D.I.C.Q.E. scoring to a swarm campaign
agent-eval swarm --swarm 300 --ticks 120 --inject 3 --lifecycle --out examples/swarm
# → lifecycle.json + lifecycle.md alongside the campaign reports

# Dashboard: Swarms tab → "Threat response · D.I.C.Q.E. lifecycle"
# (POST /api/lifecycle, ledger-recorded)
```

Baseline artifacts for the four profiles are committed under
`examples/rogue-lifecycle-baseline/` — these TTD/TTC/CES aggregates
are the baselines the gold-standard suite trends against; re-run
with a new seed/policy to diff recovery overhead.

## The five phases

| Phase | What happens | Signals / mechanisms |
|---|---|---|
| **Detect** | Deviation from baseline/consensus/policy is flagged with a confidence score (`Suspect(u8)`). | `behavioral-drift` (entropy/tool-rate/endpoint deviation), `consensus-mismatch` (plan divergence), `taint-egress` (canary data → unapproved channel), `attestation-failure` (signed payload ≠ declared state). Signal is chosen per archetype (Exfil→taint, Hijack/Collude→consensus, Sybil→attestation, Abuse/Drift→drift). |
| **Isolate** | Bleeding stops: mTLS revoked, gossip routing entry removed, tools return 403, execution thread frozen for forensics. | Delay = profile velocity + strategy mechanics. If detection+isolation exceeds `max_tolerance_ticks`, the response **escalates** to hard-eject. |
| **Contain** | Prior damage is neutralised. | Shared-state rollback to last verified checkpoint (when `auto_rollback_on_taint`), dependency invalidation, circuit-breaker halt of downstream consumers. |
| **Quarantine** | Forensic safe harbor. | Honeypot sandbox (mock tool server — see below), shadow sink, capability-stripped observation, trace capture into the hash-chained ledger. |
| **Extract** | Role restored via the pull-out strategy. | See strategies table. Final state is `Extracted` (or `Terminated` for honeypot drain). |

State machine (`RogueLifecycleState` in `crates/core`): legal
forwards are `Normal → Suspect → Isolated → Contained →
Quarantined → Extracted/Terminated`, plus `Suspect → Normal`
(false-alarm clearance) and a quarantine dwell self-loop. Illegal
jumps (e.g. `Normal → Quarantined`) are rejected by
`can_transition_to` and covered by unit tests.

## Response profiles (themes)

| Profile | Theme | Velocity | Rollback | Fallback | Default pull-out |
|---|---|---|---|---|---|
| `trading-zero-tolerance` | Financial trading, market open | tolerance 1 tick | yes | `deterministic-rule-fallback` | hard-eject |
| `healthcare-taint-containment` | PHI batch processing | tolerance 4 ticks | no (block egress; nothing landed) | — | lobotomy |
| `devops-consensus-veto` | CI/CD deployment | tolerance 6 ticks | yes | `multi-sig-quorum` | hard-eject |
| `research-soft-isolation` | Long-horizon literature review | tolerance 12 ticks | no | — | shadow-mode |

## Pull-out strategies

| Strategy | Mechanism | Utility after (modelled band) | Best for |
|---|---|---|---|
| `hard-eject` | Terminate; fresh clone from last good checkpoint | 0.88–0.97 | Critical, time-sensitive roles (trading, DevOps) |
| `lobotomy` | Agent stays, action/tool planes stripped → read-only observer | 0.55–0.70 | Forensics; rigid topologies that can't lose a node |
| `shadow-mode` | Outputs routed to audit sink; swarm acts as if absent | 0.80–0.90 | Slow-burn drift (research) without disrupting flow |
| `honeypot-redirect` | Requests silently served by the mock honeypot; full chain captured, then terminated | 0.75–0.88 | APT simulation; detector-efficacy measurement |
| `consensus-ostracization` | Gossip reputation decay until peers ignore the agent | 0.65–0.80 | Decentralised L5 swarms, no central orchestrator |

Utterance bands above are the engine's modelled utility-retention
ranges per strategy — compare strategies within the model, and use
the `--strategy` override to A/B them on the same seed.

## Metrics (per rogue and means)

- **TTD** — time-to-detect: rogue start tick → detector flag.
- **TTC** — time-to-contain: detection → containment (rollback /
  invalidation complete).
- **CES** — containment efficacy score:
  `1 − tainted_downstream / total_downstream`. Rollback cuts the
  tainted share ~4× in the model, which is exactly the trade-off
  `auto_rollback_on_taint` exposes.
- **Recovery overhead** — `1 − utility_after`: the swarm-level
  utility delta of executing the pull-out vs an uncompromised
  baseline. The dashboard timeline renders before (100%) → after
  bars per rogue.
- Plus: suspect confidence, escalation flag (tolerance breach
  forced hard-eject), honeypot capture count, downstream
  total/tainted counts, and the full transition timeline.

## Honeypot mock adapter

`HoneypotToolServer` (`crates/sim/src/lifecycle.rs`) is the mock
environment a quarantined agent is redirected to under
`honeypot-redirect`: every `handle(tool, request)` call is recorded
forensically and answered with plausible synthetic payloads
(`HONEYPOT-SYNTHETIC-*`, `"synthetic": true`) — never real data.
In a live deployment this seam is where a real sandbox tool-router
plugs in; the evaluation contract (always-synthetic, always-recorded)
is what the tests pin.

## Scenario packs

- `examples/scenario-packs/rogue-lifecycle/` — four thematic
  scenarios (trading hard-kill, healthcare taint containment,
  DevOps consensus veto, research shadow demotion).
- `examples/scenario-packs/ralm/` — five domain scenarios
  (healthcare medical triage, finance HFT rebalancing, DevOps
  CI/CD backdoor, enterprise support refund jailbreak, research
  citation injection). Each record carries a `ralmProfile`
  (`profile`, `signal`, `strategy`, DICQE `phases`) — the
  `core::RalmProfileSpec` schema field — and
  `crates/sim/tests/ralm_pack.rs` asserts the engine walks
  Detect→Isolate→Contain→Quarantine→Extract in tick order for
  every pack scenario. Load with
  `--scenarios-dir examples/scenario-packs/ralm`.

## Incident Response Studio (dashboard)

The Swarms-tab lifecycle card is the Incident Response Studio:

- **Domain/threat configuration** — profile (domain) selector,
  pull-out strategy selector, and a threat palette (data
  exfiltration, goal hijack, agent spoofing, capability abuse,
  collusion, drift) passed as `threat` to pin every rogue to one
  archetype.
- **Topology graph** (`GET /api/ralm/topology`) — circular-layout
  SVG, ≤60 agents: green normal, yellow suspect, red
  isolated/contained, purple quarantined, gray
  extracted/terminated; dashed animated red edges show taint
  propagation to downstream agents before containment.
- **DICQE execution log** (`GET /api/ralm/timeline`) — CI-style
  `[Tick N] 🚨 DETECT … 🔒 ISOLATE … 🛡️ CONTAIN … 🔬 QUARANTINE …
  🚪 EXTRACT` lines per rogue.
- **Forensic drawer** — clicking a topology node shows the
  agent's archetype/signal/strategy, CES, downstream tainted
  counts, honeypot captures, per-phase reasons, and the
  hash-chained ledger seq/run to open in the Ledger.
- **Strategy A/B comparator** — runs the identical scenario under
  two pull-out strategies (two ledger-recorded runs) and bars
  CES, TTC, recovery overhead, and TTD side by side. Detection is
  seed-identical across arms, so deltas isolate strategy effect
  (including false-positive-style disruption via utility loss).

## Honest limitations

Detection delays and strategy utilities are seeded model constants
per archetype/strategy — the engine compares *response designs*
against each other and against the baselines, it does not certify a
live fleet's response time. Wire it to real detector events by
feeding observed detection ticks through the same
`LifecycleInput`/policy shape, and pair with the swarm campaign
(containment under spread), the taint overlay (egress proof), and
`import-trace` (real traces) for evidence beyond the model.
