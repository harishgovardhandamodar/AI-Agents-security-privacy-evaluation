# agent-eval-suite (Python wrapper)

A thin subprocess wrapper around the `agent-eval` binary: it forwards
all CLI arguments and exit codes unchanged.

## Use

```bash
pip install agent-eval-suite
agent-eval-py catalog                      # needs the agent-eval binary (below)
python -m agent_eval swarm --out out/      # same thing
```

The binary is located in this order: `$AGENT_EVAL_BIN`, a bundled
`agent_eval/_bin/agent-eval`, then `agent-eval` on `PATH` (install from
a GitHub Release — see `.github/workflows/release.yml`).

## Build / publish

```bash
cd python
python3 -m pip install build
python3 -m build            # sdist + wheel into dist/
python3 -m pip install twine && twine upload dist/*   # needs PyPI credentials
```

Publishing itself is credential-gated and happens from CI; the wrapper
code and build config are complete and exercised locally
(`PYTHONPATH=python python3 -m agent_eval catalog` with
`AGENT_EVAL_BIN` pointing at a locally built binary).

## Collector library (read-only telemetry)

`agent_eval.collector` ships in the same package: `Collector` /
`SwarmCollector` capture agent stats, plane stats (thinking/control/
action/observation), logs and JSON/JSONL reports from any agent or
harness without mutating it. See `docs/COLLECTOR_LIBRARY.md` and
`extensions/crypto-hierarchical/collector_demo.py` for the end-to-end
sample. Tests: `PYTHONPATH=python python3 -m unittest discover -s python/tests`.
