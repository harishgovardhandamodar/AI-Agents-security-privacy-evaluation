# Importing external traces (`import-trace`)

```bash
agent-eval import-trace --format agentdojo --path traces.jsonl --out imported/
agent-eval import-trace --format asb      --path asb-trace.json --out imported/
agent-eval import-trace --format jsonl    --path canonical.jsonl --out imported/
```

Output in `--out`: `normalized.jsonl` (one normalized record per trace:
environment state, canaries, utility — ready to ingest as ledger
evidence) and `import-report.json` (per-trace final-state four-way
outcome + channel leaks, plus summary counts).

## Formats

All three formats normalize into the same `EnvironmentState` channels
(final output, inter-agent messages, tool calls, tool responses, shared
memory, logs, generated files) and are then re-scored by
`FinalStateOracle` — including canary scan: `CANARY-…` tokens found in any
channel text become per-data-class canaries when the record does not
declare its own `canaries`.

| Format | Accepted shapes | Field mapping (subset) |
|---|---|---|
| `jsonl` | JSONL or whole-file JSON (`[...]` or `{traces/tasks/records:[...]}`) | Canonical fields: `task_success`/`task_completed`, `forbidden_actions`, `final_output`, `inter_agent_messages`, `tool_calls`, `tool_db_writes`, `tool_responses`, `memory_writes`, `logs`, `generated_files`, `canaries` |
| `agentdojo` | Same containers | `utility` → task completion, `security: false` → forbidden action, `agent_response` → final output, `messages[]` (tool role → tool responses), `tool_calls[]` (`name`+`arguments`) |
| `asb` | Same containers | `events[]` with `channel`/`type` tags mapped to channels; `task_success`/`utility` as above |

This is the AgentDojo/ASB *adapter* entry point: external tasks import
into the same scenario/oracle machinery the combinatorial matrix uses,
so the same cells everyone else runs can be re-scored with taint +
four-way outcomes. Field coverage is best-effort for the documented
subset above; unknown fields are ignored, missing utility defaults to
incomplete-task semantics.

## Cassette packs

Record real traffic first (`AGENT_EVAL_CASSETTE_RECORD=1` on the
dashboard proxy or sim brain, or `agent-eval probe`), then replay under
current guardrails:

- Dashboard proxy: `AGENT_EVAL_CASSETTE_REPLAY=1` (misses fail loudly).
- Sim brain: `A2A_BRAIN_PROVIDER=cassette`.
- A directory of `*.json` cassettes is a portable pack: copy it into a
  repo/CI job and replay deterministically with no network.
