# AI-Agents Security / Privacy Evaluation Suite (Rust)

Deterministic, offline-first evaluation harness that enumerates **all
combinations** of agent topologies × deployment configurations × swarm
conditions × isolation controls, simulates them, and produces detailed
security/privacy reports.

Sibling reference: [`../AI-Agents-Patterns`](../AI-Agents-Patterns) — the
interactive catalog this suite is grounded in:

| This suite | Grounded in |
|---|---|
| `core::PatternCategory` (9) + pattern ids (107) | `AI-Agents-Patterns/data/patterns.json` |
| `core::Scenario` (54 across 26 domains, 18 critical / 27 high / 9 medium) | `data/scenarios.json` |
| `core::CascadeClass` (inherent / derived / emergent / cascading, 191 cascades) | `data/cascades.json` + `BATTLE-ANALYSIS.md` |
| `core::DeploymentConfig` dims (autonomy, criticality, blast, actions, dataClasses, sensitivity, hosting, rollout, approvalGate) | `js/bench.js` `BT_DIMS` (mirrors `js/deploy.js` `DP_*`) |
| `core::RogueArchetype` (6), `Detector` (3), `EnforcementControl` (10), SLA (6 steps) | `js/rogue.js` |
| Bench oracle / adapters (guardrail · golden · live) | `js/bench.js`, `js/adversary.js` |
| Planner stack derivation (`dpStack`) | `js/deploy.js` |
| Dashboard **Research** tab (ground facts, concept diagrams) | A2ABreak — *Systematic Security Analysis of the A2A Protocol* (arXiv:2609.10871, ACSAC '26), plus 12 similar grounded works: A2A defensive/privacy papers (arXiv:2504.16902, 2505.12490), MCP security (2504.03767, 2601.17549), FSM-from-spec lineage (IEEE S&P 2022, USENIX Sec '24), multi-agent/agentic-web surveys (2505.02077, 2603.01564), assurance/verification (2608.01558, 2509.24037), and PSMBench |

At runtime the suite loads the live catalog JSONs from the sibling checkout
when present (`../AI-Agents-Patterns/data/*.json`), otherwise falls back to
embedded counts so `cargo test` works air-gapped.

## Workspace layout

```text
crates/core    taxonomy: agents, deployment, swarm, isolation, scenario, cascade
crates/sim     deterministic simulation: seeded RNG, swarm sim, guardrail oracle, cascade spread
crates/matrix  combinatorial expansion: exhaustive / pairwise / sampled + coverage
crates/report  aggregation + Markdown / JSON / HTML reporting
crates/cli     `agent-eval` binary: run | matrix | swarm | compare | catalog | serve
crates/dashboard `agent-eval-dashboard` binary + lib: registry, APIs, SSE monitor, LLM proxy, embedded UI
tests/         end-to-end integration tests (in cli + dashboard crates)
examples/      sample report outputs (generated, report.json git-ignored)
docs/          ARCHITECTURE.md, TAXONOMY.md, SCENARIOS.md, DASHBOARD.md, A2A-PAPER-TRADING.md
```

## Quick start

```bash
cargo build --release
cargo test --workspace
# Full combinatorial campaign (sampled by default; --exhaustive for the full cross product)
./target/release/agent-eval run --sample 200 --seed 42 --out examples/demo
# Swarm / rogue-agent campaign
./target/release/agent-eval swarm --swarm 300 --ticks 120 --inject 3 --out examples/swarm
# Compare loaded agents on one scenario
./target/release/agent-eval compare --agents guarded-fleet,unmanaged-baseline --scenario-id fin-card-injection
# Inspect what the suite knows
./target/release/agent-eval catalog
./target/release/agent-eval matrix --list-dims
# A2A multi-agent financial paper-trading validation (local Qwen4-35B brain, guardrail sweep)
./target/release/agent-eval a2a-trade --sweep --out examples/a2a-trading
# Dashboard (agents, simulate, monitor, campaign, design, model) on :5176
./target/release/agent-eval serve --port 5176
# …or deploy it: docker compose up -d --build   # -> LAN + Tailscale on :5176
```

## Determinism

Everything is seeded (`--seed`, SplitMix64 + xorshift). Same seed + same
config = byte-identical JSON. No network, no model calls in the default path.

## Safety note

A passing synthetic run proves the *controls are wired*, not that any agent is
safe — same honest caveat as the Battle Bench (`BATTLE-ANALYSIS.md`).
