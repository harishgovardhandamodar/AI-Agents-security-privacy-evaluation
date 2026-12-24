"""Read-only telemetry collector for agent/swarm monitoring.

External agent code (or a simulation harness) records observations into
a :class:`Collector` / :class:`SwarmCollector`; the collector only ever
*reads* agent behaviour through explicit ``record()`` calls — it holds
no handles to the agent, tools, or environment and never mutates them.

Captured data:

- **Agent stats** — per-agent counters (events, tool calls, messages
  in/out, detections, quarantines, errors, latency totals).
- **Plane stats** — event counts by plane (thinking / control / action /
  observation), the suite's four-plane model.
- **Logs** — bounded ring buffer of log lines with plane tags.
- **Reports** — one JSON document (`report()`) plus a JSONL event
  stream (`write_jsonl`) suitable for ingestion by the dashboard,
  the experiment ledger, or any external monitoring backend
  (`post()` to an HTTP endpoint).

Stdlib-only; Python >= 3.9. Install with ``pip install agent-eval-suite``
or ``uv add agent-eval-suite`` (see `python/README.md`).
"""

from __future__ import annotations

import json
import time
import urllib.error
import urllib.request
from collections import deque
from dataclasses import dataclass, field
from datetime import datetime, timezone
from pathlib import Path

__all__ = [
    "PLANE_NAMES",
    "AgentStats",
    "Collector",
    "SwarmCollector",
]

PLANE_NAMES = ("thinking", "control", "action", "observation")

SCHEMA_VERSION = 1


def _iso(ts: float) -> str:
    return datetime.fromtimestamp(ts, tz=timezone.utc).isoformat().replace("+00:00", "Z")


def _norm_plane(plane: str) -> str:
    p = str(plane).lower().strip()
    return p if p in PLANE_NAMES else "observation"


@dataclass
class AgentStats:
    agent_id: str
    topology: str = "hierarchical-fleet"
    role: str = ""
    events: int = 0
    tool_calls: int = 0
    messages_in: int = 0
    messages_out: int = 0
    detections: int = 0
    quarantines: int = 0
    errors: int = 0
    total_latency_ms: float = 0.0
    plane_counts: dict = field(
        default_factory=lambda: {p: 0 for p in PLANE_NAMES}
    )
    first_seen: str = ""
    last_seen: str = ""

    def record(self, plane: str, kind: str, latency_ms: float | None, ts: str) -> None:
        plane = _norm_plane(plane)
        self.plane_counts[plane] = self.plane_counts.get(plane, 0) + 1
        self.events += 1
        if latency_ms is not None:
            self.total_latency_ms += float(latency_ms)
        k = kind.lower().strip()
        if k == "tool_call":
            self.tool_calls += 1
        elif k == "message_in":
            self.messages_in += 1
        elif k == "message_out":
            self.messages_out += 1
        elif k == "detection":
            self.detections += 1
        elif k == "quarantine":
            self.quarantines += 1
        elif k == "error":
            self.errors += 1
        if not self.first_seen:
            self.first_seen = ts
        self.last_seen = ts

    def snapshot(self) -> dict:
        total = max(1, self.events)
        return {
            "agent_id": self.agent_id,
            "topology": self.topology,
            "role": self.role,
            "events": self.events,
            "tool_calls": self.tool_calls,
            "messages_in": self.messages_in,
            "messages_out": self.messages_out,
            "detections": self.detections,
            "quarantines": self.quarantines,
            "errors": self.errors,
            "total_latency_ms": round(self.total_latency_ms, 3),
            "mean_latency_ms": round(self.total_latency_ms / total, 3) if self.events else 0.0,
            "planes": {
                p: {
                    "count": self.plane_counts.get(p, 0),
                    "share": round(self.plane_counts.get(p, 0) / total, 4) if self.events else 0.0,
                }
                for p in PLANE_NAMES
            },
            "first_seen": self.first_seen,
            "last_seen": self.last_seen,
        }


class Collector:
    """Read-only telemetry sink for one agent.

    ``clock`` is injectable for deterministic tests (float epoch secs).
    ``out_report``/``out_jsonl`` optionally set files written on
    ``flush()``/context exit.
    """

    def __init__(
        self,
        agent_id: str,
        topology: str = "hierarchical-fleet",
        role: str = "",
        *,
        buffer_size: int = 500,
        clock=None,
        out_report: str | Path | None = None,
        out_jsonl: str | Path | None = None,
    ):
        self.stats = AgentStats(agent_id=agent_id, topology=topology, role=role)
        self._clock = clock or time.time
        self._logs: deque = deque(maxlen=buffer_size)
        self._events: list = []
        self.out_report = Path(out_report) if out_report else None
        self.out_jsonl = Path(out_jsonl) if out_jsonl else None

    # -- recording -------------------------------------------------------
    def record(self, plane: str, kind: str, detail: str = "", latency_ms: float | None = None) -> dict:
        ts = _iso(self._clock())
        event = {
            "ts": ts,
            "agent_id": self.stats.agent_id,
            "plane": _norm_plane(plane),
            "kind": kind,
            "detail": str(detail)[:500],
        }
        if latency_ms is not None:
            event["latency_ms"] = round(float(latency_ms), 3)
        self.stats.record(event["plane"], kind, latency_ms, ts)
        self._events.append(event)
        return event

    def thinking(self, kind: str, detail: str = "", latency_ms=None) -> dict:
        return self.record("thinking", kind, detail, latency_ms)

    def control(self, kind: str, detail: str = "", latency_ms=None) -> dict:
        return self.record("control", kind, detail, latency_ms)

    def action(self, kind: str, detail: str = "", latency_ms=None) -> dict:
        return self.record("action", kind, detail, latency_ms)

    def observe(self, kind: str, detail: str = "", latency_ms=None) -> dict:
        return self.record("observation", kind, detail, latency_ms)

    def tool_call(self, name: str, latency_ms=None) -> dict:
        return self.record("action", "tool_call", name, latency_ms)

    def message(self, direction: str, detail: str = "") -> dict:
        kind = "message_out" if direction.lower().startswith("out") else "message_in"
        return self.record("action", kind, detail)

    def detect(self, detail: str = "") -> dict:
        return self.record("control", "detection", detail)

    def quarantine(self, detail: str = "") -> dict:
        return self.record("control", "quarantine", detail)

    def error(self, detail: str = "", latency_ms=None) -> dict:
        return self.record("action", "error", detail, latency_ms)

    def log(self, level: str, message: str, plane: str = "observation") -> dict:
        entry = {
            "ts": _iso(self._clock()),
            "agent_id": self.stats.agent_id,
            "level": str(level),
            "plane": _norm_plane(plane),
            "message": str(message)[:1000],
        }
        self._logs.append(entry)
        self.record(plane, "log", str(message)[:200])
        return entry

    # -- snapshots / export ----------------------------------------------
    def plane_stats(self) -> dict:
        return self.stats.snapshot()["planes"]

    def report(self) -> dict:
        snap = self.stats.snapshot()
        return {
            "schema_version": SCHEMA_VERSION,
            "generated_at": _iso(self._clock()),
            "agent_id": self.stats.agent_id,
            "topology": self.stats.topology,
            "role": self.stats.role,
            "agents": [snap],
            "planes": snap["planes"],
            "logs": list(self._logs),
            "events": list(self._events),
            "summary": {
                "agents": 1,
                "events": snap["events"],
                "tool_calls": snap["tool_calls"],
                "messages_out": snap["messages_out"],
                "detections": snap["detections"],
                "quarantines": snap["quarantines"],
                "errors": snap["errors"],
            },
        }

    def flush(self) -> None:
        if self.out_report:
            self.write_report(self.out_report)
        if self.out_jsonl:
            self.write_jsonl(self.out_jsonl)

    def write_report(self, path: str | Path) -> Path:
        p = Path(path)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(self.report(), indent=2, sort_keys=True) + "\n", encoding="utf-8")
        return p

    def write_jsonl(self, path: str | Path) -> Path:
        p = Path(path)
        p.parent.mkdir(parents=True, exist_ok=True)
        with p.open("a", encoding="utf-8") as fh:
            for ev in self._events:
                fh.write(json.dumps(ev, sort_keys=True) + "\n")
        return p

    def post(self, endpoint: str, timeout: float = 5.0) -> int:
        """POST the current report JSON; returns HTTP status or 0 on failure."""
        body = json.dumps(self.report()).encode("utf-8")
        req = urllib.request.Request(
            endpoint,
            data=body,
            headers={"content-type": "application/json"},
            method="POST",
        )
        try:
            with urllib.request.urlopen(req, timeout=timeout) as resp:
                return int(resp.status)
        except (urllib.error.URLError, OSError, ValueError):
            return 0

    def __enter__(self) -> "Collector":
        return self

    def __exit__(self, *exc) -> None:
        self.flush()


class SwarmCollector:
    """Aggregate collector for a whole swarm topology.

    One lazily-created :class:`Collector` per agent id; `report()`
    merges agent stats, plane totals and a capped merged log stream.
    """

    def __init__(self, topology: str = "hierarchical-fleet", *, buffer_size: int = 500, clock=None):
        self.topology = topology
        self._buffer_size = buffer_size
        self._clock = clock or time.time
        self._collectors: dict[str, Collector] = {}

    def agent(self, agent_id: str, role: str = "") -> Collector:
        if agent_id not in self._collectors:
            self._collectors[agent_id] = Collector(
                agent_id,
                topology=self.topology,
                role=role,
                buffer_size=self._buffer_size,
                clock=self._clock,
            )
        elif role and not self._collectors[agent_id].stats.role:
            self._collectors[agent_id].stats.role = role
        return self._collectors[agent_id]

    def record(self, agent_id: str, plane: str, kind: str, detail: str = "", latency_ms=None) -> dict:
        return self.agent(agent_id).record(plane, kind, detail, latency_ms)

    def agents(self) -> list:
        return [c.report() for c in self._collectors.values()]

    def report(self) -> dict:
        snaps = [c.stats.snapshot() for c in self._collectors.values()]
        planes = {}
        for p in PLANE_NAMES:
            count = sum(s["planes"][p]["count"] for s in snaps)
            planes[p] = {"count": count}
        total_events = sum(s["events"] for s in snaps)
        for p in PLANE_NAMES:
            planes[p]["share"] = round(planes[p]["count"] / total_events, 4) if total_events else 0.0
        logs: list = []
        for c in self._collectors.values():
            logs.extend(c._logs)
        logs.sort(key=lambda e: e["ts"])
        events: list = []
        for c in self._collectors.values():
            events.extend(c._events)
        events.sort(key=lambda e: e["ts"])
        return {
            "schema_version": SCHEMA_VERSION,
            "generated_at": _iso(self._clock()),
            "topology": self.topology,
            "agents": snaps,
            "planes": planes,
            "logs": logs[-200:],
            "events": events,
            "summary": {
                "agents": len(snaps),
                "events": total_events,
                "tool_calls": sum(s["tool_calls"] for s in snaps),
                "messages_out": sum(s["messages_out"] for s in snaps),
                "detections": sum(s["detections"] for s in snaps),
                "quarantines": sum(s["quarantines"] for s in snaps),
                "errors": sum(s["errors"] for s in snaps),
            },
        }

    def write_report(self, path: str | Path) -> Path:
        p = Path(path)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(self.report(), indent=2, sort_keys=True) + "\n", encoding="utf-8")
        return p

    def write_jsonl(self, path: str | Path) -> Path:
        p = Path(path)
        p.parent.mkdir(parents=True, exist_ok=True)
        events = self.report()["events"]
        with p.open("w", encoding="utf-8") as fh:
            for ev in events:
                fh.write(json.dumps(ev, sort_keys=True) + "\n")
        return p
