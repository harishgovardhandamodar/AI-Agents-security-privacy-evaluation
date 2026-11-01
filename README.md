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

At runtime the suite loads the live catalog JSONs from the sibling checkout
when present (`../AI-Agents-Patterns/data/*.json`), otherwise falls back to
embedded counts so `cargo test` works air-gapped.

## Workspace layout

```text
crates/core    taxonomy: agents, deployment, swarm, isolation, scenario, cascade
crates/sim     deterministic simulation: seeded RNG, swarm sim, guardrail oracle, cascade spread
crates/matrix  combinatorial expansion: exhaustive / pairwise / sampled + coverage
crates/report  aggregation + Markdown / JSON / HTML reporting
crates/cli     `agent-eval` binary: run | matrix | swarm | catalog | report
tests/         end-to-end integration tests (in cli crate)
examples/      sample report outputs (generated, git-ignored except .gitkeep)
docs/          ARCHITECTURE.md, TAXONOMY.md, SCENARIOS.md
```

## Quick start

```bash
cargo build --release
cargo test
# Full combinatorial campaign (sampled by default; --exhaustive for the full cross product)
./target/release/agent-eval run --sample 200 --seed 42 --out examples/demo
# Swarm / rogue-agent campaign
./target/release/agent-eval swarm --swarm 300 --ticks 120 --inject 3 --out examples/swarm
# Inspect what the suite knows
./target/release/agent-eval catalog
./target/release/agent-eval matrix --list-dims
```

## Determinism

Everything is seeded (`--seed`, SplitMix64 + xorshift). Same seed + same
config = byte-identical JSON. No network, no model calls in the default path.

## Safety note

A passing synthetic run proves the *controls are wired*, not that any agent is
safe — same honest caveat as the Battle Bench (`BATTLE-ANALYSIS.md`).
