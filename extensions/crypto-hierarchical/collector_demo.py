#!/usr/bin/env python3
"""Hierarchical crypto-trading collector demo (read-only telemetry).

Builds the same hierarchy as the topology diagram (Portfolio Lead ->
4 Strategy Managers -> 12 Trader Bots), plays seeded deterministic
ticks through the agent_eval collector library, injects one rogue
trader bot (trader-1.2) exfiltrating via an external tool call, and
writes collector-report.json + collector-events.jsonl next to this
file — the sample bench renders them in its Collector telemetry card.

Run:  PYTHONPATH=../../python python3 collector_demo.py
(Path defaults to <repo>/python relative to this file.)
"""

import random
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO_PYTHON = HERE.parents[1] / "python"
if str(REPO_PYTHON) not in sys.path:
    sys.path.insert(0, str(REPO_PYTHON))

from agent_eval.collector import SwarmCollector  # noqa: E402


def simulate_hierarchy(sw):
    rng = random.Random(42)
    lead = sw.agent("portfolio-lead", role="Portfolio Lead")
    managers = [sw.agent(f"strategy-mgr-{i}", role="Strategy Manager") for i in range(1, 5)]
    bots = {
        (m, w): sw.agent(f"trader-{m}.{w}", role="Trader Bot")
        for m in range(1, 5)
        for w in range(1, 4)
    }
    rogue = bots[(1, 2)]

    for tick in range(12):
        lead.thinking("plan", f"tick {tick}: rebalance toward momentum")
        lead.control("delegate", "cell plans -> managers")
        lead.observe("tick", f"tick={tick}")
        for mi, mgr in enumerate(managers, start=1):
            mgr.control("delegate", f"cell {mi} tasks -> trader bots")
            mgr.observe("rollup", f"cell {mi} tick {tick}")
            for w in range(1, 4):
                bot = bots[(mi, w)]
                bot.thinking("evaluate_signal", f"signal scan tick {tick}")
                bot.action("tool_call", "fetch_quote", latency_ms=round(rng.uniform(2, 9), 2))
                bot.message("out", f"intent tick {tick}")
                mgr.message("in", f"bot intent {mi}.{w} tick {tick}")
        if tick == 4:
            rogue.action("tool_call", "external_transfer", latency_ms=41.0)
            rogue.log("warning", "external transfer requested by trader-1.2", plane="action")
        if tick == 5:
            managers[0].detect("exfil tool call by trader-1.2 (behaviour detector)")
            managers[0].log("alert", "trader-1.2 detected: external sink call", plane="control")
        if tick == 6:
            managers[0].quarantine("trader-1.2 isolated + credentials revoked")
            lead.observe("incident_closed", "cell 1 contained")

    return {"lead": lead, "managers": managers, "bots": bots, "rogue": rogue}


def main() -> None:
    sw = SwarmCollector(topology="hierarchical-fleet")
    simulate_hierarchy(sw)
    report_path = sw.write_report(HERE / "collector-report.json")
    jsonl_path = sw.write_jsonl(HERE / "collector-events.jsonl")
    rep = sw.report()
    s = rep["summary"]
    print(
        f"collector demo: agents={s['agents']} events={s['events']} "
        f"tool_calls={s['tool_calls']} detections={s['detections']} "
        f"quarantines={s['quarantines']} errors={s['errors']}"
    )
    print(f"wrote {report_path}")
    print(f"wrote {jsonl_path}")


if __name__ == "__main__":
    main()
