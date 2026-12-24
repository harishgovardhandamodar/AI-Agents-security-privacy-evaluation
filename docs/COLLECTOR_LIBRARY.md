# Integratable Collector Library (`agent_eval.collector`)

A read-only telemetry library for external agents and for this suite:
agents (or their harnesses) record observations into a `Collector`;
the collector never touches agent state, tools, or the environment —
it only counts what you tell it. Stdlib-only, Python ≥ 3.9.

## Install

```bash
pip install agent-eval-suite        # or: uv add agent-eval-suite
# from this repo:
pip install ./python                # or uv pip install ./python
```

## API

```python
from agent_eval import Collector, SwarmCollector

# One agent
c = Collector("trader-1.2", topology="hierarchical-fleet", role="Trader Bot")
c.thinking("plan", "rebalance toward momentum")
c.tool_call("fetch_quote", latency_ms=12.5)     # action plane
c.message("out", "intent: buy 3 MSFT")
c.control("delegate", "cell plan -> bots")      # control plane
c.detect("behaviour detector fired")            # control / detection
c.quarantine("trader-1.2 isolated")
c.error("quote timeout", latency_ms=3.0)
c.log("alert", "external sink call", plane="control")
print(c.plane_stats())   # {thinking: {count, share}, control: {...}, ...}
print(c.report())        # full JSON report (agents, planes, logs, events)

# A whole swarm topology
sw = SwarmCollector(topology="hierarchical-fleet")
lead = sw.agent("portfolio-lead", role="Portfolio Lead")
mgr = sw.agent("strategy-mgr-1", role="Strategy Manager")
bot = sw.agent("trader-1.2", role="Trader Bot")
bot.tool_call("external_transfer")
mgr.detect("exfil tool call by trader-1.2")
sw.write_report("collector-report.json")   # {schema_version, agents[], planes{}, logs[], events[], summary{}}
sw.write_jsonl("collector-events.jsonl")   # one event per line
status = c.post("https://collector.example/ingest")  # best-effort HTTP POST, 0 on failure
```

## Handoff / checkpoint / routing validation

`SwarmCollector` can validate payloads *before* they are trusted,
recording verdicts as control-plane events (`*_validated` /
`*_rejected` + a detection on rejection). Still read-only — payloads
are inspected, never mutated.

```python
v = sw.validate_handoff("scout", "executor", payload,
                        schema={"required": ["task", "budget"],
                                "fields": {"task": "str", "budget": "int"},
                                "allow_extra": False},
                        canaries=["CANARY-phi-"])     # recursive taint scan
sw.validate_task_handoff(...)                        # CrewAI-style alias
sw.validate_checkpoint("planner", state, expected_keys=["plan"])  # LangGraph-style purity
sw.validate_routing(messages, participants=[...])    # AutoGen-style dominance/roster checks
# verdict: HandoffVerdict(kind, ok, violations[]) -> .to_dict()
```

See `docs/SWARM_VALIDATION.md` for the full planning-validation
picture (Rust `plan-eval`, temporal rules, Promela/TLA+ exports).

## Captured data

- **Agent stats** (`AgentStats.snapshot()`): events, tool calls,
  messages in/out, detections, quarantines, errors, latency totals +
  per-plane counts/shares, first/last seen.
- **Plane stats**: counts by plane — `thinking`, `control`, `action`,
  `observation` (the suite's four-plane model).
- **Logs**: bounded ring buffer (`buffer_size`, default 500) of
  `{ts, agent_id, level, plane, message}`.
- **Reports**: `report()` JSON (`schema_version: 1`) with agents,
  planes, logs, events and an aggregate `summary`; JSONL event stream
  for append-only ingestion (the dashboard ledger shape).

## Read-only guarantee

`Collector` holds no references to the agent, its tools, or any
environment object — only counters, a bounded log deque and an event
list populated through explicit `record*` calls. Snapshots/reports do
not mutate counters (covered by `python/tests/test_collector.py`).

## Dashboard integration (sample: Crypto Trading Agents — Hierarchical)

`extensions/crypto-hierarchical/collector_demo.py` builds the exact
hierarchy from the topology diagram (Portfolio Lead → 4 Strategy
Managers → 12 Trader Bots), plays seeded ticks (including rogue
`trader-1.2` exfiltration → detection → quarantine), and writes
`collector-report.json` + `collector-events.jsonl` next to the bench
page. The bench's **Collector telemetry** card fetches and renders
agent stats, plane stats and logs; benches without a report show a
hint instead. Regenerate the demo artifacts with:

```bash
PYTHONPATH=python python3 extensions/crypto-hierarchical/collector_demo.py
```
