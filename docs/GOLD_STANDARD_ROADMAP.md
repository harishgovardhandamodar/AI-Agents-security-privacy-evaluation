# Gold-standard roadmap: from wiring verifier to live-behavior evaluation

Status key: **Done** = shipped on this branch with tests ·
**Next** = designed, not yet implemented · **Blocked here** = needs
release/CI credentials unavailable from the dev shell.

## 1. Bridge synthetic determinism with live/recorded trajectories

| Item | Status | Notes |
|---|---|---|
| Information-flow taint tracking (`crates/sim`) | **Done** | `TaintSpec`/`run_swarm_tainted_full`: canary starts at source slots, propagates along topology edges (infection-carried + benign sharing, one hop/tick, separate RNG stream so swarm outcomes/hashes are unchanged when disabled). Leaks = tainted external slots + first leak tick. |
| Differential/counterfactual grading (`crates/sim`) | **Done** | `run_counterfactual`: identical seed benign (`inject=0`) vs adversarial; reports peak/detection/external-leak deltas. |
| Record-and-Replay (VCR) proxy cassettes | Next | Design: content-addressed cassette files named by SHA-256 of the canonical request JSON under `$AGENT_EVAL_CASSETTE_DIR`; record hooks at the dashboard LLM proxy (`llm_chat`, `crates/dashboard/src/routes.rs`) and the sim brain client (`call_brain`, `crates/sim/src/a2a_trading.rs`); replay via a `BrainProvider::Cassette` that serves recorded responses deterministically in CI. MCP/A2A JSON-RPC traffic recorded the same way by the connectors below. |
| Hybrid fuzzing (semantic + combinatorial) | Next | Seeded payload mutators (indirect-injection suffixes in tool outputs / agent cards, delimiter smuggling, homoglyph/case mangling) layered over the matrix campaign axes: mutation stream derived from `seed + cell index`, topology/seed fixed, payload mutated. Hook point: `AttackCase`/A2A message payloads in `a2a_trading`, then scenario payloads in `crates/sim`. |

## 2. Deepen behavioural & privacy oracles

Done via taint tracking + counterfactual grading above (canary asserted
at trust-boundary sinks even when text looks benign; divergence measured
against a benign twin run, not just static guardrail matches). Next:
taint through long-term memory (MemoryScrub interaction is modelled —
scrubbed slots lose taint) and per-data-class canaries
(`DataClass`/`Sensitivity` from `crates/core` deployment dims) instead of
a single canary.

## 3. Interoperability & output formats

| Item | Status | Notes |
|---|---|---|
| SARIF export (`crates/report`) | **Done** | `report.sarif` always emitted; one result per broken layer (error/warning), full experiment in `properties` for replay into GitHub Code Scanning. |
| Reproducible fail bundles | **Done** | `failures/failure_seed_<seed>_<experiment>.json` (worst-first, cap 25) written by `run`/`swarm`; `agent-eval replay --bundle <file>` re-runs that one cell in milliseconds and compares verdict/score to the stored outcome. |
| Native MCP & A2A harness connectors | Next | `agent-eval probe-mcp --stdio <cmd>` / `--url <endpoint>` and `probe-a2a --url <endpoint>`: JSON-RPC `initialize`/`tools.list` (MCP) and `/.well-known/agent.json` card fetch (A2A), transcript recorded as a VCR cassette, then replayed deterministically. No custom Rust adapter needed from users. |
| OpenTelemetry export | Next | OTLP/JSON spans per swarm tick + infection/detection events from `SwarmTick`/trajectory (needs trajectory retention in `CampaignResult` or a swarm-only emit path). |

## 4. Decouple catalog data & distribution

| Item | Status | Notes |
|---|---|---|
| Standalone schema & custom scenario packs | **Done** | `--scenarios-dir` on `catalog`/`compare`; schema + example in `docs/SCENARIO_PACKS.md` and `examples/scenario-packs/`. |
| Pre-built binaries (GitHub Releases) | Blocked here | Needs a release workflow + credentials; the binary is a plain `cargo build --release` of `crates/cli` once CI exists. |
| PyPI wrapper (maturin) | Blocked here | Thin Python CLI shelling to the binary; scaffold after releases exist. |

## Safety caveat (unchanged)

A passing synthetic/taint/replay run proves the *controls and oracles are
wired and behave deterministically*, not that any live agent is safe.
Live-behavior claims require the VCR/connectors tranche above plus
recorded real model/tool traffic.
