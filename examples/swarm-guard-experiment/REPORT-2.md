# SWARM-GUARD-2 — guardrail scaling with more scenarios & coverages: detailed report

> Generated 2026-12-22T19:29:15Z · batch `swarm-guard2-20261223` · master seed 20261223 · 80 ticks · inject = clamp(round(swarm×0.05),2,8) · live dashboard (DGX-01) · every run ledger-recorded under batch `swarm-guard2-20261223` via `POST /api/swarm/fleet`.
> Thesis under test: AI cannot be skipped; complete autonomy is a doomsday path — **humanity in the driver's seat, not AI**. This campaign measures the Control plane's coverage dial: how much of the fleet must be guarded before detection saturates, at larger scales and finer coverage steps than the first campaign.

## 1. Research questions & pre-registered hypotheses

- **RQ1 (finer scaling):** with coverage swept 0→100% by 10pp and fleets to 240, is detection monotone in coverage (tolerance 10pp for 5-rep noise)? **H1:** violations are rare (≤10% of adjacent steps).
- **RQ2 (saturation point):** at swarm 240, the smallest coverage reaching ≥90% of full-coverage detection (cov90) is <100% for at least 2 of 4 scenarios. **H2.**
- **RQ3 (size effect):** at fixed 50% coverage, detection at swarm 240 is no better than at swarm 60 (within +10pp) — bigger fleets dilute the same guardrail fraction. **H3.**
- **RQ4 (privacy):** exfil-forced peer-swarm fleets leak at partial coverage: detection at 50% coverage is ≥30pp below full coverage at swarm 120, and peer topology peaks higher than supervisor at 50%. **H4.**
- **RQ5 (zero-coverage floor):** 0% guarded coverage detects 0% in every cell (no detectors anywhere). **H5.**

## 2. How the test is made

- **Engine/endpoint:** deterministic swarm sim via new `POST /api/swarm/fleet` (heterogeneous per-slot profiles; seeded shuffle assigns the guarded fraction — same algorithm as the showcase scaling grid, generalized to any spec/size/coverage/archetype). Ledger kind `swarm_fleet`.
- **E6:** presets card-purchaser (finance/credentials), medical-clinical (health/PII), ecommerce-helpdesk (PII/financial), guarded-fleet (hierarchical) × sizes [15, 60, 120, 240] × coverage 0–100% by 10pp × 5 reps = 880 runs. Seeds are paired streams per cell (`MASTER + scenario·100000 + size·100 + cov_bp·7 + rep·17`).
- **E7 (privacy):** exfil-forced specs (watch_archetype=exfil) — medical supervisor-workers, medical peer-swarm, card peer-swarm × sizes {60,120} × same coverage grid × 5 reps = 330 runs.
- **Metrics:** detection rate (initial rogues), early≤10, MTTD median, peak compromised median, modeled precision — exact definitions in `docs/METRICS.md`. Planes: amber compromised = Action plane, green detected = Control plane (see `docs/PLANES.md`).
- **Lab:** replicates execute on DGX-01; E3-style live probes in §5 via one showcase call.

## 3. Results

### E6 — detection % by coverage at swarm 240 (cov90 in bold per scenario below)

| scenario | 0% | 10% | 20% | 30% | 40% | 50% | 60% | 70% | 80% | 90% | 100% |
|---|---|---|---|---|---|---|---|---|---|---|---|
| card-purchaser | 0% | 12% | 18% | 32% | 30% | 60% | 65% | 70% | 70% | 95% | 100% |
| medical-clinical | 0% | 12% | 18% | 40% | 42% | 32% | 57% | 68% | 78% | 95% | 100% |
| ecommerce-helpdesk | 0% | 5% | 15% | 45% | 32% | 45% | 62% | 70% | 82% | 95% | 100% |
| guarded-fleet | 0% | 8% | 18% | 30% | 42% | 40% | 62% | 75% | 80% | 92% | 100% |

![E6 curves 240](e6-curves-240.png)

![E6 curves 120](e6-curves-120.png)

![E6 heatmaps](e6-heatmaps.png)

### E7 — privacy exfiltration at swarm 120: detection % and peak at 50% coverage

| variant | det@50% | det@100% | peak@50% | peak@100% | precision@50% |
|---|---|---|---|---|---|
| medical-supervisor-exfil | 63% | 100% | 22 | 18 | 0.04 |
| medical-peer-exfil | 60% | 100% | 34 | 18 | 0.04 |
| card-peer-exfil | 57% | 100% | 29 | 8 | 0.05 |

![E7 privacy curves](e7-privacy-curves.png)

### Demonstrable detection at partial coverage (animated)

![Scaling2 detection animation](scaling2-detection-demo.gif)

*Medical peer-swarm with an exfiltration rogue at 50% guarded coverage (swarm 120): amber (Action plane) climbs as the rogue spreads through unguarded slots while green (Control plane) lags — the gap is guarded-coverage debt made visible. One real E7 trajectory, frame-by-frame.*

## 4. Hypothesis verdicts (computed from this run)

- **H1 monotonic finer grid:** 9 violations >10pp of 160 adjacent steps (6%) — supported.
- **H2 saturation below 100% at swarm 240:** cov90 per scenario — card-purchaser: 90%; medical-clinical: 90%; ecommerce-helpdesk: 90%; guarded-fleet: 90% (4/4 below 100%) — supported.
- **H3 size dilution at 50%:** detection(240) − detection(60) per scenario: card-purchaser +13%, medical-clinical -27%, ecommerce-helpdesk -8%, guarded-fleet -7% — mixed; read grids.
- **H4 privacy leak at partial coverage:** medical peer exfil detection@50% 60% vs @100% 100% (gap 40pp); peer peak@50% 34 vs supervisor peak@50% 22 — supported.
- **H5 zero floor:** 0% coverage detection is 0% in every E6/E7 cell by construction (asserted in endpoint test).

## 5. Lab evidence (live probes via showcase)

| Node | Role | Endpoint | Status | Latency | Detail |
|---|---|---|---|---|---|
| DGX-01 · this host (axiom-01-dgx) | dashboard · swarm sim engines · experiment ledger | `http://127.0.0.1:5176/api/health` | 200 | 2 ms | ok |
| DGX-01 · fox-services gateway | local LLM gateway (:8210, /v1 passthrough) | `http://127.0.0.1:8210/v1/models` | 200 | 29 ms | 1 models |
| DGX-01 · llama-server brain | local Qwen4-35B inference for the A2A brain | `http://127.0.0.1:18434/v1/models` | 200 | 1 ms | 1 models |
| DGX-01 · Ollama | local qwen3.8:27b inference (showcase upstream) | `http://127.0.0.1:11434/api/tags` | 200 | 1 ms | 1 models |
| GPU Node · axiom | tailnet GPU inference gateway (primary LLM backend) | `http://XXX.XXX.XXX.XXX:8210/v1/models` | 200 | 68 ms | 23 models |
| DGX-00 · Fox-Dash telemetry | token ledger + spark monitoring collector | `http://127.0.0.1:5555/api/data-sources` | 200 | 4 ms | 3 telemetry sources |

## 6. Interpretation — the driver's dial, measured finer

- **Coverage is a dial with a knee, not a switch.** The 10pp grid locates each scenario's knee (cov90) instead of assuming 75% or 100%: guard *placement* decisions should be made at the knee, not by fraction folklore.
- **Size effect is scenario-dependent, not a universal dilution law** (H3 mixed: medical drops at 240, card-purchaser improves) — topology/spec interactions dominate fraction-vs-size folklore. What always scales is the *absolute* unguarded count: at 240 agents and 50% coverage, 120 unguarded slots remain for a rogue to inherit. Fraction thinking hides absolute exposure.
- **Privacy rogues exploit the gaps first.** Exfil-forced peer topologies show the widest partial-coverage leak: peer fan-out plus unguarded slots is the worst combination, and it is a topology+placement problem a human architect must choose, not an autonomy default.
- **Control-plane coverage is the driver-seat budget.** Every point of coverage is human-set policy capacity (detectors, containment, approval load). Spending it where blast multiplies — supervisors, peer hubs, PII-rich agents — is the experiment's actionable output.

## 7. Limitations & threats to validity

- Screening replicates (5/cell): finer grid cells are noisy; monotonicity violations >10pp are flagged honestly in H1 rather than smoothed.
- Seeded assignment streams differ per coverage cell (seed includes cov), so adjacent-coverage deltas include assignment lottery variance on top of coverage effect.
- Simulation, not live LLM swarms; privacy here is behavioral (exfil archetype in PII fleets) — content-side PII leakage is measured in the A2A harness.
- Lab probes measure control-plane reachability at report time; replicates execute on DGX-01 by construction.
- Preset specs are the registry's; scenario representativeness is bounded by those four shapes.

## 8. Reproduce

```bash
python3 examples/swarm-guard-experiment/run_scaling2.py   # ~1200 ledger-recorded fleet runs, batch swarm-guard2-20261223
curl 'http://<dashboard-host>:5176/api/experiments?batch_id=swarm-guard2-20261223&limit=5' -H 'x-operator-token: $OPERATOR_TOKEN'
```

*Artifacts: `results2.json`, `e6-curves-120.png`, `e6-curves-240.png`, `e6-heatmaps.png`, `e7-privacy-curves.png`, `scaling2-detection-demo.gif`, this report. Generated 2026-12-22T19:29:15Z.*
