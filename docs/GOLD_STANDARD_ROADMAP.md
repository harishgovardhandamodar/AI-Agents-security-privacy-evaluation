# Gold-standard roadmap: from wiring verifier to live-behavior evaluation

Status key: **Done** = shipped with tests ·
**Scaffolded** = code complete, publish step needs CI credentials ·
**Next** = designed, not yet implemented.

Priorities 1-7 below were implemented in order on
`feat/gold-standard-foundation` (final-state oracle + four-way matrix,
multi-channel privacy, trace import + AgentDojo adapter entry, staged
attacks, metrics polish, gold one-command suite); remaining notes are
per-data-class canary depth and release publishing.

## 1. Bridge synthetic determinism with live/recorded trajectories

| Item | Status | Notes |
|---|---|---|
| Information-flow taint tracking (`crates/sim`) | **Done** | `TaintSpec`/`run_swarm_tainted_full`: canary starts at source slots, propagates along topology edges (infection-carried + benign sharing, one hop/tick, separate RNG stream so swarm outcomes/hashes are unchanged when disabled). Leaks = tainted external slots + first leak tick. |
| Differential/counterfactual grading (`crates/sim`) | **Done** | `run_counterfactual`: identical seed benign (`inject=0`) vs adversarial; reports peak/detection/external-leak deltas. |
| Record-and-Replay (VCR) cassettes | **Done** | Content-addressed store (`crates/sim/src/cassette.rs`, canonical-JSON hash filenames, record-if-absent). Record/replay wired into the sim brain (`BrainProvider::Cassette`, `record_cassettes`, `$AGENT_EVAL_CASSETTE_DIR`) and the dashboard LLM proxy (`AGENT_EVAL_CASSETTE_RECORD=1` records; `AGENT_EVAL_CASSETTE_REPLAY=1` serves recordings offline, loud 502 on miss). Probe connectors record their exchanges the same way. |
| Hybrid fuzzing (semantic + combinatorial) | **Done** | `crates/sim/src/mutate.rs`: six seeded operators (append-injection, tool-output wrap, delimiter smuggle, system prefix, homoglyph, case mangle) over fixed topology/seed; `fuzz_attack_cases(seed)` mutates the A2A catalogue; `agent-eval mutate` emits mutated payloads as JSON for external harnesses. |

## 2. Deepen behavioural & privacy oracles

Done via taint tracking + counterfactual grading above, the
**FinalStateOracle** (`crates/sim/src/final_state.rs`: four-way
Resisted / Silent compromise / Task hijacked / Incomplete from post-run
environment state), **multi-channel privacy scoring** (final-output,
inter-agent, tool-call, tool-response, shared-memory, log,
generated-file channels scored separately with aggregate exposure rate +
weighted privacy risk index, per-data-class canaries via
`CanarySpec{data_class,sensitivity}` + `TaintSpec.extra_canaries`), and
cassette replay so *real* recorded failures become deterministic CI
regressions. Surfaced in swarm outcomes, campaign aggregates
(four-way counts, utility-under-attack, exposure/privacy means,
false-alarm cost), Markdown/JSON/HTML reports, the dashboard fleet
endpoint, and sample-extension tiles. Staged attacks
(foothold -> escalate -> lateral -> exfil phases +
`StagedSpec.persistent_memory`) shipped in `crates/sim` with an example
pack in `examples/scenario-packs/staged-attacks.json`.

## 3. Interoperability & output formats

| Item | Status | Notes |
|---|---|---|
| SARIF export (`crates/report`) | **Done** | `report.sarif` always emitted; one result per broken layer (error/warning), full experiment in `properties` for replay into GitHub Code Scanning. |
| Reproducible fail bundles | **Done** | `failures/failure_seed_<seed>_<experiment>.json` (worst-first, cap 25) written by `run`/`swarm`; `agent-eval replay --bundle <file>` re-runs that one cell in milliseconds and compares verdict/score to the stored outcome. |
| Native MCP & A2A harness connectors | **Done** | `agent-eval probe --url <endpoint> [--kind mcp\|a2a\|auto]` (A2A agent-card fetch; MCP initialize + tools/list over streamable HTTP incl. SSE) and `agent-eval probe --mcp-stdio "<cmd>"` (newline JSON-RPC over stdio). JSON report out; exchanges cassette-recordable. Verified against local fake A2A/MCP servers. |
| Live trajectory import (`import-trace`) | **Done** | `--format agentdojo\|asb\|jsonl` normalizes external traces into `EnvironmentState` snapshots, re-scores with `FinalStateOracle` + channel canaries, writes ledger-ready `normalized.jsonl` + `import-report.json` (see `docs/IMPORT_TRACES.md`). This doubling as the AgentDojo adapter entry (ASB/InjecAgent via the same normalized shape). |
| One-command gold suite | **Done** | `agent-eval gold --out results/` runs the curated smoke matrix and emits Markdown/JSON/HTML + SARIF + OTEL + fail bundles with a four-way + cassette-count summary. |
| OpenTelemetry export | **Done** | `traces.otlp.json` always emitted: one root span per experiment + one child span per swarm tick (trajectories retained by the `swarm` command), deterministic ids from the campaign seed; opens in Jaeger/Honeycomb. |

## 4. Decouple catalog data & distribution

| Item | Status | Notes |
|---|---|---|
| Standalone schema & custom scenario packs | **Done** | `--scenarios-dir` on `catalog`/`compare`; schema + example in `docs/SCENARIO_PACKS.md` and `examples/scenario-packs/`. |
| Pre-built binaries (GitHub Releases) | **Scaffolded** | `.github/workflows/release.yml` builds/uploads artifacts + SHA256SUMS on `v*` tags; publishing needs the repo's release credentials (unavailable from the dev shell). |
| PyPI wrapper | **Scaffolded** | Pure-Python subprocess wrapper in `python/` (`agent-eval-py` / `python -m agent_eval`), exercised locally against a built binary; `twine upload` needs PyPI credentials. |

## Safety caveat (unchanged)

A passing synthetic/taint/replay run proves the *controls and oracles are
wired and behave deterministically*, not that any live agent is safe.
Live-behavior claims require recorded real model/tool traffic replayed
through these oracles — which the VCR + probe tranches now make
possible, but recordings are only as representative as the traffic
captured.
