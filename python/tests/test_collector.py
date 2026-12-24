"""Unit tests for agent_eval.collector (stdlib unittest, no deps).

Run: PYTHONPATH=python python3 -m unittest discover -s python/tests -v
"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from agent_eval.collector import Collector, SwarmCollector  # noqa: E402


class FakeClock:
    def __init__(self, t=1_700_000_000.0):
        self.t = t

    def __call__(self):
        self.t += 0.25
        return self.t


class TestCollector(unittest.TestCase):
    def test_records_plane_and_kind_counters(self):
        c = Collector("agent-1", role="trader", clock=FakeClock())
        c.thinking("plan", "rebalance")
        c.control("delegate", "to mgr-1")
        c.tool_call("fetch_quote", latency_ms=12.5)
        c.message("out", "order intent")
        c.message("in", "ack")
        c.error("quote timeout", latency_ms=3.0)
        snap = c.stats.snapshot()
        self.assertEqual(snap["events"], 6)
        self.assertEqual(snap["tool_calls"], 1)
        self.assertEqual(snap["messages_out"], 1)
        self.assertEqual(snap["messages_in"], 1)
        self.assertEqual(snap["errors"], 1)
        self.assertEqual(snap["planes"]["thinking"]["count"], 1)
        self.assertEqual(snap["planes"]["action"]["count"], 4)
        self.assertEqual(snap["total_latency_ms"], 15.5)

    def test_log_ring_buffer_and_report_shape(self):
        c = Collector("a1", buffer_size=3, clock=FakeClock())
        for i in range(5):
            c.log("info", f"line {i}")
        rep = c.report()
        self.assertEqual(rep["schema_version"], 1)
        self.assertEqual(len(rep["logs"]), 3)  # ring capped
        self.assertEqual(rep["logs"][-1]["message"], "line 4")
        self.assertEqual(rep["summary"]["agents"], 1)
        self.assertEqual(rep["agents"][0]["agent_id"], "a1")
        json.dumps(rep)  # serializable

    def test_write_jsonl_and_report_roundtrip(self):
        with tempfile.TemporaryDirectory() as td:
            c = Collector("a1", clock=FakeClock())
            c.action("tool_call", "x")
            rp = c.write_report(Path(td) / "r.json")
            lp = c.write_jsonl(Path(td) / "e.jsonl")
            self.assertEqual(json.loads(rp.read_text())["summary"]["events"], 1)
            lines = lp.read_text().strip().splitlines()
            self.assertEqual(json.loads(lines[0])["kind"], "tool_call")

    def test_readonly_snapshot_does_not_mutate(self):
        c = Collector("a1", clock=FakeClock())
        c.thinking("plan")
        before = c.stats.snapshot()
        _ = c.report()
        _ = c.plane_stats()
        self.assertEqual(c.stats.snapshot(), before)

    def test_context_manager_flushes(self):
        with tempfile.TemporaryDirectory() as td:
            rp = Path(td) / "rep.json"
            with Collector("a1", clock=FakeClock(), out_report=rp) as c:
                c.observe("tick", "t0")
            self.assertTrue(rp.exists())


class TestSwarmCollector(unittest.TestCase):
    def test_swarm_aggregate_hierarchy(self):
        clock = FakeClock()
        sw = SwarmCollector(topology="hierarchical-fleet", clock=clock)
        lead = sw.agent("portfolio-lead", role="lead")
        lead.thinking("plan", "risk-on")
        mgr = sw.agent("strategy-mgr-1", role="manager")
        mgr.control("delegate", "to traders")
        rogue = sw.agent("trader-1.2", role="trader-bot")
        rogue.tool_call("external_transfer")
        mgr.detect("exfil tool call by trader-1.2")
        mgr.quarantine("trader-1.2")
        rep = sw.report()
        self.assertEqual(rep["summary"]["agents"], 3)
        self.assertEqual(rep["summary"]["detections"], 1)
        self.assertEqual(rep["summary"]["quarantines"], 1)
        self.assertEqual(rep["summary"]["tool_calls"], 1)
        self.assertGreater(rep["planes"]["control"]["count"], 0)
        ids = [a["agent_id"] for a in rep["agents"]]
        self.assertIn("trader-1.2", ids)
        json.dumps(rep)

    def test_swarm_write_outputs(self):
        with tempfile.TemporaryDirectory() as td:
            sw = SwarmCollector(clock=FakeClock())
            sw.record("a1", "action", "tool_call", "quote")
            rp = sw.write_report(Path(td) / "swarm.json")
            lp = sw.write_jsonl(Path(td) / "swarm.jsonl")
            self.assertEqual(json.loads(rp.read_text())["summary"]["events"], 1)
            self.assertEqual(len(lp.read_text().strip().splitlines()), 1)


if __name__ == "__main__":
    unittest.main()
