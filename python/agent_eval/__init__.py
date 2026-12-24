"""Lightweight Python wrapper for the agent-eval binary.

Locates the `agent-eval` executable (in order):
1. `$AGENT_EVAL_BIN`
2. a binary bundled inside this package (`agent_eval/_bin/`)
3. `agent-eval` on PATH (e.g. installed from a GitHub Release)

and forwards all arguments to it, returning its exit code. See README.md.
"""

import os
import shutil
import subprocess
import sys

__version__ = "0.1.0"

from .collector import PLANE_NAMES, AgentStats, Collector, SwarmCollector, HandoffVerdict  # noqa: E402,F401


def find_binary():
    env = os.environ.get("AGENT_EVAL_BIN")
    if env:
        return env
    here = os.path.dirname(os.path.abspath(__file__))
    for name in ("agent-eval", "agent-eval.exe"):
        bundled = os.path.join(here, "_bin", name)
        if os.path.isfile(bundled):
            return bundled
    return shutil.which("agent-eval")


def main(argv=None):
    binary = find_binary()
    if not binary:
        print(
            "agent-eval: binary not found. Install it from a GitHub Release "
            "(https://github.com/harishgovardhandamodar/AI-Agents-security-privacy-evaluation/releases), "
            "put it on PATH, or set AGENT_EVAL_BIN to its location.",
            file=sys.stderr,
        )
        return 127
    args = list(sys.argv[1:] if argv is None else argv)
    return subprocess.run([binary, *args]).returncode


if __name__ == "__main__":
    raise SystemExit(main())
