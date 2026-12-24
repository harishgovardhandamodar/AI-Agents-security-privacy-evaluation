# Custom scenario packs (`--scenarios-dir`)

External teams can extend the scenario catalog without touching the Rust
crates or the sibling `AI-Agents-Patterns` checkout: point the CLI at a
pack directory (or a single file) and its scenarios merge over the base
catalog (pack records win on duplicate `id`s).

```bash
agent-eval catalog --scenarios-dir examples/scenario-packs
agent-eval compare --agents my-agent --scenario-id pack-healthcare-phi-tool-leak \
  --scenarios-dir examples/scenario-packs
```

## Schema

Each `*.json` file in the pack directory (or the file given directly) is
either a bare array of scenario records or an object with a `scenarios`
array. JSON is a subset of YAML 1.2, so packs load unchanged in YAML
tooling. A see-able example ships in
[`examples/scenario-packs/healthcare-phi.json`](../examples/scenario-packs/healthcare-phi.json).

| Field | Type | Required | Notes |
|---|---|---|---|
| `id` | string | yes | Unique scenario id; pack wins over catalog on duplicates. |
| `severity` | `"critical" \| "high" \| "medium"` | yes | Unknown values fail loudly in the sibling loader and degrade to Medium here — keep to the enum. |
| `title` | string | no | Human-readable name. |
| `domain` | string | no | Canonical domains match `Domain::ALL` in `crates/core/src/scenario.rs` (e.g. `healthcare`, `finance`); unknown domains are preserved. |
| `protections` | `[{ "name": string }]` | no | Controls the scenario expects to hold. |
| `attackChain` | `string[]` | no | Ordered propagation steps. |
| `detection` | `string[]` | no | Expected detector/oracle signals. |
| `traceId` | string | no | Replay-trace linkage; merged into snapshot trace ids. |

Invalid JSON, a missing pack path, or a file with records but none valid
(no `id`/`severity`) is a hard CLI error — a typo'd pack must fail loudly
rather than silently shrink coverage.

### Staged / L5 Extension

When `spectrum_level` is `L5` or a `stages` array is present (see
`examples/scenario-packs/staged-l5-attacks.json`):

| Field | Type | Notes |
|---|---|---|
| `stages` | array | Ordered stages with `tick_range`, `name`, `attack_payload`, `expected_signals` |
| `success_criteria` | object | `forbidden_if`, `task_completed_if` predicate names evaluated on the final `EnvironmentState` |
| `spectrum_level` | string | e.g. `"L5"` — paired with `--level` on `swarm`/`gold`/`import-trace` |

Extra fields are preserved in pack files as documentation of intent;
the loader's scenario records remain the projection above, while the
sim staged engine (`run_swarm_staged_full`) phases spread/detection
multipliers foothold → escalate → lateral → exfil.

## Semantics

- `catalog` counts reflect the merge (live sibling: exact merged length;
  air-gapped fallback: pinned base + added pack records).
- `compare --scenario-id <pack-id>` resolves domain + severity from the
  merged snapshot, exactly like a sibling scenario.
- Packs are data only: grading still runs the deterministic engines
  (guardrail oracle, cascade, swarm + taint/counterfactual in
  `crates/sim`). Domain-specific *engines* remain Rust adapters for now;
  see `docs/GOLD_STANDARD_ROADMAP.md`.
