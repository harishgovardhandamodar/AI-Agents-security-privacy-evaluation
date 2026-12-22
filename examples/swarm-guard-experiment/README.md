# SWARM-GUARD experiment — swarm security/privacy, demonstrable detection

**Start here:** [`REPORT-2.md`](REPORT-2.md) for the scaling v2 campaign (finer coverages, larger fleets, privacy variants), then [`REPORT.md`](REPORT.md) — hypotheses (pre-registered), method,
results, computed verdicts, lab evidence, limitations, reproduction. Mermaid
diagrams with explanations: campaign architecture, rogue lifecycle, E1
ablation, E2b privacy-blast matrix, E4 autonomy dial, E5 threshold trade-off
(all verified rendering in headless Chromium, 6/6, zero console errors).

- `run_scaling2.py` — v2 scaling campaign via `POST /api/swarm/fleet`: 4 scenarios × sizes {15,60,120,240} × coverage 0–100% by 10pp × 5 reps + exfil-forced privacy variants; artifacts `results2.json`, `e6-*.png`, `e7-*.png`, `scaling2-detection-demo.gif`, `REPORT-2.md`.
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

Reproduce: `python3 examples/swarm-guard-experiment/run_experiment.py` (v1) or `run_scaling2.py` (v2)
(dashboard must be up; token via `OPERATOR_TOKEN` env or repo `.env`).
