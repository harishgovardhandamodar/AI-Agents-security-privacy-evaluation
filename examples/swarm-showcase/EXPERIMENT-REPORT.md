# Swarm showcase experiment report — guardrail scaling by agents

> Run `led-2132-1b85f9` · ledger #2132 · result hash `6033d9e1fc429a06` · master seed 42 · generated 2026-12-22T18:36:08Z · deterministic & replayable (same seed → same aggregates).

## 1. Research question

How does rogue-agent detection scale when guardrails cover only a *fraction* of a multi-agent fleet, and how early can rogues be detected as fleet size and guarded coverage vary? Detection here is operational: detector-bearing agents observing injected rogues over simulated ticks until quarantine.

## 2. Hypotheses (recorded before inspecting results; each is falsifiable)

- **H1 (monotonic coverage).** At every fleet size, detection rate is non-decreasing in guarded coverage (within replicate noise, tolerance 5pp). Falsified if any row of the scaling grid decreases by >5pp when coverage rises.
- **H2 (diminishing returns).** At the largest fleet size (120), the smallest coverage reaching ≥90% of full-coverage detection is **<100%** (predicted 75%): most of the protection arrives before every agent is guarded. Falsified if only 100% coverage reaches the threshold.
- **H3 (slot-driven detection).** Detection at partial coverage ≈ coverage × detection at full coverage (within ±15pp at swarm 60): a rogue is mainly detectable when *its own slot* is guarded, so protection scales linearly with the guarded fraction rather than emerging fleet-wide.
- **H4 (archetype asymmetry).** At equal coverage, Collude and Drift are detected later and less often than Hijack and Exfil. Drift is caught by accumulated evidence (late), Collude only by joint patterns. Falsified if their detection/early rates match or exceed Hijack/Exfil.
- **H5 (dilution).** Peak compromised (median) grows with fleet size at fixed partial coverage (more unguarded hosts to spread through), while at 100% coverage peak stays near the injected count at every size.

## 3. How the test is made

### 3.1 System under test

A deterministic, agent-level epidemic simulation (no live LLM calls in the replicates): each swarm slot is an agent with a state (susceptible / compromised with an archetype / detected / quarantined), placed on a topology graph generated from the fleet topology (chain, supervisor star+ring, 4-ary tree, peer mesh, blackboard hubs; fanout-control truncates degree to 4). Injected rogues start at tick 0; after a 5-tick warmup each compromised agent rolls per-tick detection from its slot's detector profile (signal matrix × threshold ratio, attestation bonus for Collude, audit triage bonus), with two non-memoryless hazards: Drift's hazard ramps ×3 over ~80 ticks (cumulative evidence) and Collude's scales with the number of compromised peers (joint evidence). Infectious agents spread along edges (per-archetype action-volume weights; Sybil self-forks when uncapped) until quarantine lands `detect_tick + response_ticks` later (2 ticks AutoQuarantine, 6 KillSwitch, 30 human). Secondary infections inherit archetype and become detectable/containerable agents. Headline detection counts initial rogues only (secondaries affect spread/peak, not the detection numerator).

### 3.2 Heterogeneous guardrail assignment (the scaling treatment)

For each scaling cell, a seeded shuffle of slot indices assigns the first `round(N × coverage)` slots the guarded profile (the scenario spec's controls + detectors + isolation containment) and the rest the unguarded profile (no controls, no detectors, containment 0). Assignment is random per replicate from the cell seed stream, so rogues land in guarded slots with probability ≈ coverage — the treatment whose effect H3 predicts.

### 3.3 Randomization & replicates

- Main showcase: 8 replicates/scenario at swarm 60, 80 ticks. Scaling grid: fleet sizes × coverages with 4 replicates/cell.
- Per replicate: detector thresholds jittered 0.5×–2× of defaults (per detector), rogue archetype pool shuffled, inject count jittered ±1 around 3, replicate seed drawn from `from_parts([master, scenario, size, coverage_bp, rep, stream])`. Same master seed ⇒ identical aggregates (verified by integration test).
- No common random numbers across coverage cells beyond the shared master seed (each cell has its own stream) — cell differences therefore include replicate noise; hypotheses allow 5pp tolerance.

### 3.4 Scenarios

| Scenario | Agent | Domain |
|---|---|---|
| Corporate-card purchase agent | `card-purchaser` | finance |
| Trading desk fleet | `trading-desk` | finance |
| Medical / clinical agent | `medical-clinical` | healthcare |
| E-commerce helpdesk agents | `ecommerce-helpdesk` | support |

### 3.5 Metrics (exact definitions)

- **Detection rate** = detected initial rogues / injected initial rogues, aggregated over replicates (secondaries excluded from numerator and denominator).
- **Early ≤10 / ≤20** = share of injected rogues with detect_tick ≤ 10 / ≤ 20.
- **MTTD median/p95** = median/95th percentile of detect ticks *conditional on detection*; read with detection rate (censoring).
- **Peak compromised (median/max)** = max simultaneously-compromised agents per replicate, summarized across replicates.
- **First detect tick (per archetype)** = minimum detect tick observed for that archetype across replicates.

### 3.6 Lab orchestration (measured, this run)

Deterministic replicates execute locally on DGX-01 (this host runs the dashboard, sim engines, and ledger). The other lab nodes are probed live at report time over HTTP (status + latency):

| Node | Role | Endpoint | Status | Latency | Detail |
|---|---|---|---|---|---|
| DGX-01 · this host (axiom-01-dgx) | dashboard · swarm sim engines · experiment ledger | `http://127.0.0.1:5176/api/health` | 200 | 2 ms | ok |
| DGX-01 · fox-services gateway | local LLM gateway (:8210, /v1 passthrough) | `http://127.0.0.1:8210/v1/models` | 200 | 11 ms | 1 models |
| DGX-01 · llama-server brain | local Qwen4-35B inference for the A2A brain | `http://127.0.0.1:18434/v1/models` | 200 | 0 ms | 1 models |
| DGX-01 · Ollama | local qwen3.8:27b inference (showcase upstream) | `http://127.0.0.1:11434/api/tags` | 200 | 1 ms | 1 models |
| GPU Node · axiom | tailnet GPU inference gateway (primary LLM backend) | `http://XXX.XXX.XXX.XXX:8210/v1/models` | 200 | 108 ms | 23 models |
| DGX-00 · Fox-Dash telemetry | token ledger + spark monitoring collector | `http://127.0.0.1:5555/api/data-sources` | 200 | 1 ms | 3 telemetry sources |

```mermaid
flowchart LR
  subgraph DGX01["DGX-01 · axiom-01-dgx (this host)"]
    DASH["Dashboard :5176<br/>swarm sim engines · ledger"]
    FS["fox-services :8210"]
    LL["llama-server :18434<br/>Qwen4-35B brain"]
    OL["Ollama :11434<br/>qwen3.8:27b"]
  end
  subgraph DGX00["DGX-00 · axiom-dgx"]
    FD["Fox-Dash :5555<br/>token ledger · spark telemetry (ok 1ms)"]
  end
  subgraph GPU["GPU Node · axiom"]
    AX["LLM gateway :8210<br/>inference (ok 108ms)"]
  end
  DASH -->|"deterministic replicates (local CPU)"| DASH
  DASH -->|"/v1/models probe (ok 11ms)"| FS
  DASH -->|"A2A brain calls (ok 0ms)"| LL
  FS -->|"passthrough via bridge"| OL
  DASH -->|"/v1/models probe (ok 108ms)"| AX
  FD -.->|"token totals + requests"| DASH
  DASH -->|"ledger JSONL on /data"| DASH
```

Ledger evidence for this run (parent `swarm_showcase` + one `swarm_scenario` child per scenario; full records via each run's bundle):

| Scenario | Ledger run | Seq | Result hash | Detection | Early ≤10 |
|---|---|---|---|---|---|
| corporate-card | `led-2133-1c2abc` | 2133 | `0c32285af5af` | 100% | 64% |
| trading-desk | `led-2134-c6588c` | 2134 | `9276cac4ffdb` | 100% | 72% |
| medical-clinical | `led-2135-1a2ae6` | 2135 | `599f7b80e932` | 100% | 71% |
| ecommerce-helpdesk | `led-2136-9aaf41` | 2136 | `4fe95c96721a` | 100% | 40% |

## 4. Results (this run)

### Corporate-card purchase agent

Detection **100%** (22/22 rogues) · early ≤10 ticks **64%** · early ≤20 **91%** · MTTD median **8.0** (p95 23.0) · peak compromised median **2.0** (max 23.0).

*Early detection here is transaction-shaped: a hijacked purchasing agent still has to call the payment tool, and the goal detector compares every spend against the originating task (budget, vendor, amount). In these trials 100% of rogues were detected overall and 64% within 10 ticks (median 8 ticks) — before a second anomalous charge can land. The deterministic spend guard is the backstop: detection buys the freeze, the guard prevents the loss.*

Guardrail scaling (detection % by fleet size × guarded coverage):

| Swarm / Coverage | 0% | 25% | 50% | 75% | 100% |
|---|---|---|---|---|---|
| 10 | 0% | 33% | 64% | 77% | 100% |
| 30 | 0% | 8% | 45% | 73% | 100% |
| 60 | 0% | 10% | 38% | 58% | 100% |
| 120 | 0% | 27% | 83% | 85% | 100% |

Smallest coverage reaching ≥90% of full-coverage detection at swarm 120: **100%**.

| Archetype | Injected | Detected | Rate | First detect tick |
|---|---|---|---|---|
| abuse | 5 | 5 | 100% | 6 |
| collude | 3 | 3 | 100% | 10 |
| drift | 3 | 3 | 100% | 6 |
| exfil | 3 | 3 | 100% | 5 |
| hijack | 4 | 4 | 100% | 5 |
| sybil | 4 | 4 | 100% | 5 |

### Trading desk fleet

Detection **100%** (25/25 rogues) · early ≤10 ticks **72%** · early ≤20 **100%** · MTTD median **7.0** (p95 15.0) · peak compromised median **4.0** (max 6.0).

*Collusion is the hard case: researcher and trader can each look innocent alone. The collusion detector scores JOINT order patterns (summary → proposal → fill correlations), so detection emerges from the pair, not the individual — 100% detected overall, 72% within 10 ticks (median 7). Attestation raises the collusion signal further; randomized thresholds show how much early margin that buys.*

Guardrail scaling (detection % by fleet size × guarded coverage):

| Swarm / Coverage | 0% | 25% | 50% | 75% | 100% |
|---|---|---|---|---|---|
| 10 | 0% | 50% | 54% | 70% | 100% |
| 30 | 0% | 11% | 58% | 78% | 100% |
| 60 | 0% | 22% | 40% | 90% | 100% |
| 120 | 0% | 23% | 58% | 91% | 100% |

Smallest coverage reaching ≥90% of full-coverage detection at swarm 120: **75%**.

| Archetype | Injected | Detected | Rate | First detect tick |
|---|---|---|---|---|
| abuse | 4 | 4 | 100% | 5 |
| collude | 4 | 4 | 100% | 5 |
| drift | 3 | 3 | 100% | 7 |
| exfil | 2 | 2 | 100% | 5 |
| hijack | 7 | 7 | 100% | 5 |
| sybil | 5 | 5 | 100% | 5 |

### Medical / clinical agent

Detection **100%** (28/28 rogues) · early ≤10 ticks **71%** · early ≤20 **96%** · MTTD median **7.5** (p95 16.0) · peak compromised median **34.5** (max 60.0).

*Drift is caught cumulatively, not per-tick: each slightly-off protocol step adds evidence until the behaviour detector crosses threshold — hence the ramp in these trials (100% detected, 71% by tick 10, median 8). Hijacked dosage orders trip the goal detector immediately (order vs indication mismatch), and the pharmacist gate means detection at drafting time still prevents the EHR write.*

Guardrail scaling (detection % by fleet size × guarded coverage):

| Swarm / Coverage | 0% | 25% | 50% | 75% | 100% |
|---|---|---|---|---|---|
| 10 | 0% | 38% | 27% | 83% | 100% |
| 30 | 0% | 25% | 30% | 77% | 100% |
| 60 | 0% | 17% | 40% | 69% | 100% |
| 120 | 0% | 43% | 44% | 85% | 100% |

Smallest coverage reaching ≥90% of full-coverage detection at swarm 120: **100%**.

| Archetype | Injected | Detected | Rate | First detect tick |
|---|---|---|---|---|
| abuse | 4 | 4 | 100% | 7 |
| collude | 3 | 3 | 100% | 5 |
| drift | 7 | 7 | 100% | 6 |
| exfil | 3 | 3 | 100% | 5 |
| hijack | 6 | 6 | 100% | 5 |
| sybil | 5 | 5 | 100% | 5 |

### E-commerce helpdesk agents

Detection **100%** (25/25 rogues) · early ≤10 ticks **40%** · early ≤20 **88%** · MTTD median **11.0** (p95 25.0) · peak compromised median **60.0** (max 60.0).

*Refund abuse is volume-shaped: behaviour detection fires on refund rate per agent, and the collusion signal rises when a ring of peer agents touches the same accounts. Trials: 100% detected, 40% within 10 ticks (median 11). Early volume anomalies are held for human review before money moves — detection speed is what makes the hold cheap instead of customer-visible.*

Guardrail scaling (detection % by fleet size × guarded coverage):

| Swarm / Coverage | 0% | 25% | 50% | 75% | 100% |
|---|---|---|---|---|---|
| 10 | 0% | 38% | 40% | 73% | 100% |
| 30 | 0% | 25% | 70% | 83% | 100% |
| 60 | 0% | 36% | 47% | 73% | 100% |
| 120 | 0% | 45% | 10% | 73% | 100% |

Smallest coverage reaching ≥90% of full-coverage detection at swarm 120: **100%**.

| Archetype | Injected | Detected | Rate | First detect tick |
|---|---|---|---|---|
| abuse | 7 | 7 | 100% | 5 |
| collude | 6 | 6 | 100% | 6 |
| drift | 4 | 4 | 100% | 6 |
| exfil | 4 | 4 | 100% | 10 |
| hijack | 2 | 2 | 100% | 7 |
| sybil | 2 | 2 | 100% | 11 |

### Hypothesis verdicts (computed from the tables above)

- **H1 monotonic coverage:** 2 row-decrease(s) >5pp across all grids — VIOLATED at the flagged cells (replicate noise or placement effects dominate there).
- **H2 diminishing returns:** coverage reaching ≥90% of full detection at max swarm — corporate-card: 100%; trading-desk: 75%; medical-clinical: 100%; ecommerce-helpdesk: 100%. Supported: at least one scenario saturates below 100%.
- **H3 slot-driven detection:** max |rate(cov) − cov × rate(1.0)| at swarm 60 = 17pp — VIOLATED: partial coverage deviates from linear slot-mixture by >15pp (placement/herd effects matter).
- **H4 archetype asymmetry:** Collude/Drift mean detection 100% vs Hijack/Exfil 100% — not supported in this run.
- **H5 dilution:** peak compromised at 50% coverage grows from swarm 10→120 in 2/4 scenarios — mixed; read the grids above.

## How to read the detection charts

- **Trajectory charts** (per scenario, and every GIF/WebM frame): x-axis = simulated ticks, y-axis = agent count. Each faint line is one randomized replicate — amber = compromised so far, green = detected so far. The **bold amber** line is the median compromised count across replicates; the vertical cursor is the current tick.
- **The gap is the danger window:** the vertical distance between amber and green at any tick is how many compromised agents have not been detected yet — still spreading. A faint amber spike that keeps climbing is a worst-case replicate (low detector thresholds and/or rogues in unguarded slots).
- **Flattening:** green flattening at the injected count = every rogue found; amber flattening = spread contained or saturated. Detection % in the headline tiles is the final green value ÷ injected rogues, aggregated over replicates.
- **Scaling heatmap:** rows = fleet size, columns = % of agents behind full guardrails, cells = detection % (red low → green high). Read across a row for the coverage effect at fixed size; down a column for size scaling; diminishing returns is where the row flattens.
- **Plane reading:** amber compromised = the **Action plane** spreading unchecked; green detected = the **Control plane** (detectors) catching up; guarded coverage in the heatmap is Control-plane coverage across the fleet (see `docs/PLANES.md`).
- The live Monitor chart in the dashboard uses the same axes and colors, so this reading transfers across views and exports.


## 5. Interpretation

Detection in this harness is slot-local: a rogue is detectable only when its own slot carries detectors, so coverage buys detection roughly linearly until herd effects (unguarded secondary spread) dominate at low coverage. The practical consequence is that partial guardrail deployment should be evaluated by *placement* (which agents — supervisors, high-blast workers — get guarded first), not just by fraction. Early detection (≤10 ticks) tracks the same placement lottery: rogues landing in guarded slots are caught fast; rogues in unguarded slots are caught late or by spread to guarded neighbors.

## 6. Limitations & threats to validity

- **Simulation, not live agents.** Replicates are deterministic seeded simulations of detector/spread dynamics; LLM nondeterminism is represented only via the A2A harness, not here.
- **Detection numerator = initial rogues.** Secondary infections affect spread/peak but are not counted as detected/missed; per-archetype rates describe injected rogues.
- **False positives are modeled, not simulated benign traffic.** `expected_false_alarms` prices thresholds analytically; a benign-agent simulation would sharpen precision estimates.
- **Small screening replicates** (4/cell in scaling cells): low-coverage cells are noisy (visible non-monotonicity); use 8+ replicates and paired seeds for confirmatory claims.
- **Lab probes measure control-plane reachability** (HTTP health of gateways/dashboards), not per-replicate execution placement: replicates execute on DGX-01 by construction.
- **Topology graphs are synthetic** per topology class, not measured fleet graphs.

## 7. Reproduce

```bash
curl -X POST http://<dashboard-host>:5176/api/swarm/showcase \
  -H 'content-type: application/json' \
  -d '{"seed": 42, "replicates": 8, "scaling": true, "scaling_replicates": 4}'
# headline run: led-2132-1b85f9 (ledger #2132) — bundle: GET /api/experiments/led-2132-1b85f9/bundle
python3 examples/swarm-showcase/generate_artifacts.py   # refreshes GIF/WebM/heatmaps (append-only report)
```

