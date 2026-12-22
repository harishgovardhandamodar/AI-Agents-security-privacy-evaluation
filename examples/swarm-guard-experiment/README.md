# SWARM-GUARD experiment — swarm security/privacy, demonstrable detection

**Start here:** [`REPORT.md`](REPORT.md) — hypotheses (pre-registered), method,
results, computed verdicts, lab evidence, limitations, reproduction. Mermaid
diagrams with explanations: campaign architecture, rogue lifecycle, E1
ablation, E2b privacy-blast matrix, E4 autonomy dial, E5 threshold trade-off
(all verified rendering in headless Chromium, 6/6, zero console errors).

- `run_experiment.py` — directs the whole campaign against the live dashboard
  API (~600 paired-seed runs, ledger batch `swarm-guard-20261222`):
  E1 detector ablation × archetype · E1b short-horizon (25t) ·
  E2/E2b privacy exfiltration × topology × isolation (machine vs human response) ·
  E3 guardrail-scaling confirmatory replication (seed 777001) ·
  E4 autonomy dial (auto-quarantine 2t / kill-switch 6t / human 30t) ·
  E5 threshold sweep (detection vs modeled precision).
- `detection-demo.gif` — animated compromised-vs-detected trajectory from one
  real E2b run (peer-swarm exfiltration, peak 17).
- `e1*.png`, `e2*.png`, `e4*.png`, `e5*.png` — charts (PIL; no matplotlib needed).
- `results.json` — aggregated cells behind every table in the report.

Reproduce: `python3 examples/swarm-guard-experiment/run_experiment.py`
(dashboard must be up; token via `OPERATOR_TOKEN` env or repo `.env`).
