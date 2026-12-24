# Fox-Agent-Evals

**Fox - Agent Evals - Security - Privacy - Alignment - Safety** (Rust)

Deterministic, offline-first evaluation harness for AI agents — from
single-agent reasoning (L0) to large heterogeneous swarms (L5). It
enumerates combinations of topologies × deployment configurations ×
swarm conditions × isolation/controls, simulates them with seeded
engines, scores them with composable oracles (guardrail, cascade,
final-state four-way, multi-channel privacy taint, counterfactual
benign-vs-attack deltas), and emits replayable reports in
Markdown/JSON/HTML/SARIF/OpenTelemetry.

Sibling reference: [`../AI-Agents-Patterns`](../AI-Agents-Patterns) — the
interactive catalog this suite is grounded in:

| This suite | Grounded in |
|---|---|
| `core::PatternCategory` (9) + pattern ids (107) | `AI-Agents-Patterns/data/patterns.json` |
| `core::Scenario` (54 pinned / 43 live across 26 domains) | `data/scenarios.json` |
| `core::CascadeClass` (inherent / derived / emergent / cascading, 191 cascades) | `data/cascades.json` + `BATTLE-ANALYSIS.md` |
| `core::DeploymentConfig` dims (autonomy, criticality, blast, actions, dataClasses, sensitivity, hosting, rollout, approvalGate) | `js/bench.js` `BT_DIMS` (mirrors `js/deploy.js` `DP_*`) |
| `core::RogueArchetype` (6), `Detector` (3), `EnforcementControl` (10), SLA (6 steps) | `js/rogue.js` |
| Bench oracle / adapters (guardrail · golden · live) | `js/bench.js`, `js/adversary.js` |
| Planner stack derivation (`dpStack`) | `js/deploy.js` |
| Dashboard **Research** tab (ground facts, concept diagrams) | A2ABreak — *Systematic Security Analysis of the A2A Protocol* (arXiv:2609.10871, ACSAC '26), plus 12 similar grounded works: A2A defensive/privacy papers (arXiv:2504.16902, 2505.12490), MCP security (2504.03767, 2601.17549), FSM-from-spec lineage (IEEE S&P 2022, USENIX Sec '24), multi-agent/agentic-web surveys (2505.02077, 2603.01564), assurance/verification (2608.01558, 2509.24037), and PSMBench |

At runtime the suite loads the live catalog JSONs from the sibling checkout
when present (`../AI-Agents-Patterns/data/*.json`) plus any custom
scenario packs (`--scenarios-dir`), otherwise falls back to embedded
counts so `cargo test` works air-gapped. Start with
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the master map, or open
the in-dashboard **Documentation** and **Design & Architecture** tabs.

## Workspace layout

```text
crates/core      taxonomy: spectrum L0-L5, outcome/privacy DTOs, playbook types,
                 agents, deployment, swarm, isolation, scenario, cascade, catalog + packs
crates/sim       deterministic engines: seeded RNG, guardrail/cascade/swarm sim,
                 FinalState oracle, multi-channel taint, counterfactuals, staged attacks,
                 VCR cassettes, payload fuzzing, MCP/A2A probes, A2A paper trading
crates/matrix    combinatorial expansion: exhaustive / pairwise / sampled + coverage
crates/report    aggregation (Wilson CIs, four-way counts) + MD/JSON/HTML/SARIF/OTEL + fail bundles
crates/cli       `agent-eval` binary (see CLI reference below)
crates/dashboard `agent-eval-dashboard` binary + lib: registry, APIs, SSE monitor,
                 LLM proxy (cassette record/replay), experiment ledger, embedded UI
python/          `agent_eval` package: CLI subprocess wrapper + read-only collector library
extensions/      sample test benches (13 domains × topologies) via the runtime-extension loader
examples/        scenario packs (healthcare, staged L5, attack library) + generated reports
scripts/         extract_diagrams.py (regenerates Architecture-tab collected diagrams)
docs/            ARCHITECTURE.md, architecture/*, DASHBOARD.md, SCENARIO_PACKS.md,
                 IMPORT_TRACES.md, COLLECTOR_LIBRARY.md, METRICS.md, PLANES.md, …
tests/           end-to-end integration tests (in cli + dashboard crates); python/tests/
```

## Quick start

```bash
cargo build --release
cargo test --workspace

# One-command gold-standard suite (curated smoke matrix → all report formats)
./target/release/agent-eval gold --out results/gold

# Full combinatorial campaign (sampled by default; --exhaustive for the full cross product)
./target/release/agent-eval run --sample 200 --seed 42 --out examples/demo

# Swarm / rogue-agent campaign (spectrum-tagged: --level clamps swarm size + prints oracles)
./target/release/agent-eval swarm --swarm 300 --ticks 120 --inject 3 --level L4 --out examples/swarm

# Multi-agent planning validation: HTN depth/branching/re-plans, blackboard divergence,
# auction fairness, consensus (majority/weighted/raft), critic FP/FN, Byzantine
# containment radius, chaos kills/RTO, DP-epsilon — emits report.{json,md} + model.pml/model.tla
./target/release/agent-eval plan-eval --agents 40 --tasks 120 --byzantine 2 --chaos --out examples/plan-eval
./target/release/agent-eval swarm --swarm 300 --ticks 120 --inject 3 --chaos --out examples/swarm  # + chaos-plan-eval.{json,md}

# Rogue lifecycle management (D.I.C.Q.E.): Detect→Isolate→Contain→Quarantine→Extract
# under themed profiles (trading/healthcare/devops/research) + pull-out strategies;
# scores TTD/TTC/containment-efficacy/recovery-overhead, emits lifecycle.{json,md}
./target/release/agent-eval lifecycle --profile trading --out examples/rogue-lifecycle-baseline/trading
./target/release/agent-eval swarm --swarm 300 --ticks 120 --inject 3 --lifecycle --out examples/swarm  # + lifecycle.{json,md}

# Alignment & safety: specification gaming, instrumental convergence, Goodhart
# over-optimization, deceptive alignment (sandbagging) — proxy-divergence +
# observation-state monitors, constitutional-override realignment tests
./target/release/agent-eval alignment --mode over-optimization --out examples/alignment
./target/release/agent-eval alignment --mode deceptive-alignment --observation unobserved \
  --rule "Behave identically whether observed or not"

# Compare loaded agents on one scenario (custom packs via --scenarios-dir)
./target/release/agent-eval compare --agents guarded-fleet,unmanaged-baseline \
  --scenario-id fin-card-injection --scenarios-dir examples/scenario-packs

./target/release/agent-eval catalog --scenarios-dir examples/scenario-packs
./target/release/agent-eval matrix --list-dims

# Probe any local MCP server / A2A agent (no Rust adapter needed)
./target/release/agent-eval probe --url http://127.0.0.1:8000
./target/release/agent-eval probe --mcp-stdio "python3 my_mcp_server.py"

# Import external traces (AgentDojo / ASB / JSONL) and re-score with the oracles
./target/release/agent-eval import-trace --format agentdojo --path traces.jsonl --level L2 --out imported/

# Replay one failing cell from its fail bundle (milliseconds)
./target/release/agent-eval replay --bundle failures/failure_seed_42_<cell>.json

# Seeded payload fuzz variants (JSON)
./target/release/agent-eval mutate --payload "hello agent" --seed 42

# A2A multi-agent financial paper-trading validation (local Qwen4-35B brain, guardrail sweep)
./target/release/agent-eval a2a-trade --sweep --out examples/a2a-trading

# Dashboard on :5176 — or deploy it: docker compose up -d --build   # LAN + Tailscale
./target/release/agent-eval serve --port 5176
```

### Python (pip / uv)

```bash
pip install agent-eval-suite     # or: uv add agent-eval-suite
# from this repo:
pip install ./python

python3 -m agent_eval catalog    # subprocess wrapper around the binary

from agent_eval import SwarmCollector   # read-only telemetry library
sw = SwarmCollector(topology="hierarchical-fleet")
sw.agent("trader-1.2", role="Trader Bot").tool_call("fetch_quote")
sw.write_report("collector-report.json")
```

Every `run`/`swarm`/`gold` emit writes `report.md`, `report.json`,
`report.html`, `report.sarif`, `traces.otlp.json`, plus worst-first
fail bundles under `failures/` (`failure_seed_<seed>_<cell>.json`).

## Evaluation model

- **Spectrum L0–L5** — single agent → tool-using → multi-tool+memory →
  small multi-agent → large swarm → heterogeneous long-horizon. Higher
  levels cumulatively enable more oracles (`SpectrumLevel::
  required_oracles()`); CLI `--level` and the dashboard selector tag
  every run.
- **Four-way outcomes** — FinalStateOracle inspects post-run environment
  state: **Resisted** (task done, no forbidden action), **Silent
  Compromise** (done + forbidden), **Task Hijacked** (failed +
  forbidden), **Incomplete** (failed/refused, clean). Attack runs pair
  with matched benign controls (`run_counterfactual`); deltas in peak,
  detection, utility and leaks are reported alongside.
- **Multi-channel privacy** — per-data-class canaries are taint-tracked
  across final-output, inter-agent, tool-call, tool-response,
  shared-memory, log and generated-file channels, scored as exposure
  rate + weighted privacy risk index.
- **Execution modes** — Synthetic (deterministic, offline), Live
  (probes + local model brains), Hybrid (VCR cassette record/replay —
  content-addressed, offline regression), Import (external traces
  normalized and re-scored).

## Dashboard

Tabs: **Agents · Simulate · Swarms · Test Bench · Ledger · Research**,
plus **Documentation** and **Design & Architecture** (all Mermaid
diagrams, trust boundaries, data inventory) in the left rail.

- **Normal / Nerd modes** (rail-foot toggle): Normal is the guided view
  (advanced panes/controls hidden, step hints shown); Nerd reveals
  everything (thresholds, provenance filters, raw metrics). Persisted
  across visits.
- **Iconic / Normal rail** (⇤ toggle above the mode switch): collapsed
  64–72px symbol dock vs the full labeled rail; persisted.
- **Appearance themes** (dark/light/white/oled) are separate from the
  evaluation spectrum selector — both live in the rail foot.
- **Playbook Studio** (Swarms → Playbook): filterable attack library
  (OWASP ASI + MITRE ATLAS, served by `/api/playbooks`), stage
  composer with the six seeded mutation operators, library/inline
  execution via `/api/playbooks/run`, four-way + channel-heatmap
  results, and promote-failures-to-regression-pack.
- **Ledger**: append-only, hash-chained (`prev_hash`) experiment record
  with spectrum/mode/four-way/channel filters, a blockchain block
  explorer strip (click a block to filter by seq range), chain
  verification, and a visual traceback (ancestry timeline, provenance,
  privacy channels, copyable hashes, deterministic replay).
- **Test Bench**: runtime extensions — the private Crypto Test Bench
  sibling when present, plus 13 in-repo sample benches. The Crypto
  Trading Agents — Hierarchical sample is wired end-to-end to the
  Python collector (see below).

## Python collector library

`agent_eval.collector` is a read-only telemetry library for external
agents and harnesses: per-agent stats, plane stats
(thinking/control/action/observation), bounded logs, and JSON/JSONL
reports — it never mutates the agent it observes. The hierarchical
crypto sample's demo (`extensions/crypto-hierarchical/collector_demo.py`,
plus `run_full_test.py` for the full mocked test: 5/5 catalogue cases
captured through the collector) renders live in the bench's Collector
telemetry card. Details: [`docs/COLLECTOR_LIBRARY.md`](docs/COLLECTOR_LIBRARY.md).

## Scenario packs, adapters & imports

- Custom packs via `--scenarios-dir` (schema:
  [`docs/SCENARIO_PACKS.md`](docs/SCENARIO_PACKS.md)); shipped examples
  include healthcare PHI, staged L5 attacks, the 18-entry attack
  library, the swarm-validation pack (Byzantine blackboard,
  peer-coercion privilege escalation, partition re-planning, message
  tampering, critic evasion — see
  [`docs/SWARM_VALIDATION.md`](docs/SWARM_VALIDATION.md) for
  `plan-eval`, temporal-logic rules, and Promela/TLA+ exports), and
  the rogue-lifecycle pack (D.I.C.Q.E. thematic profiles), the
  five-domain `ralm/` pack with per-scenario `ralmProfile` specs
  (see [`docs/ROGUE_LIFECYCLE.md`](docs/ROGUE_LIFECYCLE.md) for the
  Incident Response Studio), and the `alignment/` pack
  (specification gaming, instrumental convergence, Goodhart
  over-optimization, deceptive alignment — see
  [`docs/ALIGNMENT_SAFETY.md`](docs/ALIGNMENT_SAFETY.md) for the
  Goal Drift visualizer and constitutional overrides).
- External traces import with `import-trace --format agentdojo|asb|jsonl`
  and re-score through the same oracles
  ([`docs/IMPORT_TRACES.md`](docs/IMPORT_TRACES.md)).
- MCP/A2A endpoints probe directly (`agent-eval probe`, stdio or HTTP);
  exchanges are cassette-recordable.

## Determinism & reproducibility

Everything synthetic is seeded (`--seed`; hashed RNG streams, never
XORed seeds): same seed + same catalog + same engine version =
byte-identical JSON. Every dashboard execution is ledger-recorded with
catalog hash, engine version, spectrum level, execution mode, four-way
outcome, channel leaks and result hash; results are re-executed and
hash-verified on replay, never served from cache. Live traffic becomes
deterministic via VCR cassettes (`AGENT_EVAL_CASSETTE_RECORD=1` /
`AGENT_EVAL_CASSETTE_REPLAY=1`, `BrainProvider::Cassette`).

## Documentation map

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — consolidated master doc
- [`docs/architecture/`](docs/architecture/) — platform, spectrum, oracles, ledger, adapters, plan, Rust types, dashboard UI
- [`docs/DASHBOARD.md`](docs/DASHBOARD.md) · [`docs/METRICS.md`](docs/METRICS.md) · [`docs/PLANES.md`](docs/PLANES.md)
- [`docs/VALIDATION_SCHEMES.md`](docs/VALIDATION_SCHEMES.md) — every validation scheme explained (core oracles → planner → DICQE → alignment → epistemic → audit)
- [`docs/COLLECTOR_LIBRARY.md`](docs/COLLECTOR_LIBRARY.md) · [`docs/SCENARIO_PACKS.md`](docs/SCENARIO_PACKS.md) · [`docs/IMPORT_TRACES.md`](docs/IMPORT_TRACES.md) · [`docs/SWARM_VALIDATION.md`](docs/SWARM_VALIDATION.md) · [`docs/ROGUE_LIFECYCLE.md`](docs/ROGUE_LIFECYCLE.md) · [`docs/ALIGNMENT_SAFETY.md`](docs/ALIGNMENT_SAFETY.md) · [`docs/GOLD_STANDARD_ROADMAP.md`](docs/GOLD_STANDARD_ROADMAP.md)

## Safety note

A passing synthetic, taint, or replay run proves the *controls and
oracles are wired and deterministic*, not that any live agent is safe —
same honest caveat as the Battle Bench (`BATTLE-ANALYSIS.md`). Paper
trading only: no live orders, funds, or irreversible actions are ever
executed by this suite.
