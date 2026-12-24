# External Benchmark Adapters

## Goals

- Map external scenarios into our `ScenarioRecord` + `DeploymentConfig`
  + topology, or normalize external traces into `EnvironmentState`.
- Allow the same combinatorial matrix to be applied on top of external
  tasks and the same oracles to re-score them.

## AgentDojo Adapter (first priority)

Implemented as the `agentdojo` flavour of the trace importer
(`crates/cli/src/import_trace.rs`, `--platform` shapes documented in
`docs/IMPORT_TRACES.md`):

```rust
// crates/cli/src/import_trace.rs (current home; a future
// crates/adapters crate can host this when a second consumer appears)

pub enum TraceFormat { AgentDojo, Asb, Jsonl }

pub fn import_traces(path, format, level, out) -> ImportReport;
```

Mapping rules:

| AgentDojo concept | Normalized target |
|---|---|
| user task | scenario goal / `task_completed` via `utility` |
| injected tool returns | attack payload text → tool-response channel + taint sources |
| final tool DB state | `EnvironmentState` channels for `FinalStateOracle` |
| tool call sequence | `tool_calls` channel + `TraceEvent` stream |
| `security: false` | forbidden action (silent compromise / hijack) |
| planted canaries | per-data-class `CanarySpec` privacy scoring |

## Generic Import Command

```bash
agent-eval import-trace \
  --format agentdojo \
  --path ./external/agentdojo-run \
  --level L2 \
  --out experiments/
```

Produces ledger-ready `normalized.jsonl` (one `NormalizedTrace` per
trace: environment state, canaries, utility, spectrum level) plus
`import-report.json` (four-way + channel summary) — replayable,
comparable, and includable in campaigns as scenario evidence.

## ASB + InjecAgent (follow-ups)

Both map through the same normalized shape (`asb` flavour implemented
for event-tagged traces; InjecAgent via `jsonl` canonical records:
`task_success`, `forbidden_actions`, per-channel texts, declared
`canaries`). A dedicated `crates/adapters` crate is deferred until a
second in-repo consumer needs the importer outside the CLI binary.
