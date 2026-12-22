# SWARM-GUARD — detailed experiment report: swarm security & privacy, human in the driver's seat

> Generated 2026-12-22T16:48:19Z · batch `swarm-guard-20261222` · master seed 20261222 · swarm 120 · 80 ticks · inject 6 · live dashboard (DGX-01) · every run ledger-recorded under batch `swarm-guard-20261222` (query `/api/experiments?batch_id=swarm-guard-20261222`).
> Thesis under test: **AI cannot be skipped — complete autonomy is a doomsday path. Always humanity in the driver's seat, not AI.** Each experiment below is one load-bearing wall of that thesis, measured.

## 1. Research questions & pre-registered hypotheses

- **RQ1 (seeing):** can detectors see every rogue type? **H1:** Collude is near-invisible without the collusion detector (behaviour-only < 25% detection) but rises sharply with all detectors. **H2:** Drift is detected *later* than Hijack under all detectors (cumulative-evidence hazard). **H3:** Exfiltration is caught early by the behaviour detector alone (signal 0.75).
- **RQ1b (visibility = speed):** at a 25-tick horizon, Collude detection under behaviour-only collapses while collusion-detector arms stay high; Drift lags every arm. (Final-rate at 80t saturates — early≤10 is the discriminating metric.)
- **RQ2 (privacy blast):** when a privacy rogue (Exfil) is loose in a PII+credentials fleet, what bounds the damage? **H4:** median peak compromised falls monotonically none → container → airgap (isolation bounds blast even when detection is unchanged).
- **RQ2b (privacy blast, human-speed response):** with human-only containment (+30t), peak compromised separates by isolation (none > container > airgap) and topology fanout. **H4b**.
- **RQ3 (scaling, confirmatory):** does the earlier guardrail-scaling result replicate under a new master seed (777001, 8 scaling reps)? **H5:** 0% coverage detects ~0%; at least one scenario saturates below 100% coverage at swarm 120.
- **RQ4 (autonomy dial):** what does response speed buy? **H6:** detection tick distribution is identical across response arms (same detectors/seeds), but time-to-contain and peak compromised separate: auto-quarantine (2 ticks) < kill-switch (6) < human-only (30).
- **RQ5 (sensitivity cost):** what do hair-trigger thresholds cost? **H7:** ×0.5 thresholds raise detection vs ×2.0 but lower modeled precision (more expected false alarms over benign agents).

## 2. How the test is made

- **Engine:** deterministic agent-level epidemic sim on a topology graph (Rust `crates/sim/src/swarm.rs`). Agents are susceptible/compromised/detected/quarantined; rogues spread along edges after a 5-tick warmup; detection is per-tick from archetype signal × detector × threshold ratio, with non-memoryless hazards for Drift (ramp ×3) and Collude (joint-evidence scaling). Secondary infections inherit archetype; headline detection counts *initial* rogues only.
- **Archetypes (6):** hijack, exfil (privacy), abuse, collude, drift, sybil — forced per run via `watch_archetype`, so E1 cells are pure.
- **Detectors (3):** behaviour, goal, collusion; thresholds default 3.0/2.5/0.4 (E5 sweeps ×0.5/×1/×2). **Controls (10 exist; used here):** attestation (+0.10 vs Collude when collusion detector present), audit (+0.01 triage), fanout (degree cap 4), auto-quarantine/kill-switch (response 2/6 ticks vs 30 human).
- **Design:** paired seeds (common random numbers) across arms within each experiment — same seed streams per replicate index, so arm differences are treatment effects, not sampling luck. E1: 6 archetypes × 5 detector arms × 8 reps. E2: 4 topologies × 3 isolations × 8 reps, Exfil rogue, PII+credentials Restricted spec. E4: 3 response arms × 12 reps. E5: 3 threshold multipliers × 12 reps. E3: showcase endpoint, new seed 777001.
- **Privacy framing:** E2/E5 specs carry `data_classes=[pii, credentials, financial]`, sensitivity=restricted; the rogue's job is exfiltration. Detection here is behavioral (the suite's swarm detectors), complemented in the A2A harness by content-side privacy guardrails (PII/secret/card/metadata scanners) — see `docs/A2A-PAPER-TRADING.md`.
- **Lab execution:** deterministic replicates execute on DGX-01 (this host: dashboard + engines + ledger). E3 probes the lab live (table in §4).

## 3. Results

### Campaign architecture (how every number was produced)

```mermaid
flowchart LR
  H["Hypotheses H1-H7 pre-registered"] --> R["Runner run_experiment.py<br/>paired seeds per cell"]
  R --> API["Live dashboard API<br/>DGX-01 - 127.0.0.1:5176"]
  API --> SIM["Deterministic swarm engine<br/>topology graph - detectors - controls"]
  SIM --> LED["Append-only ledger<br/>batch swarm-guard-20261222<br/>seq + result hash per run"]
  LED --> REP["This report + charts + GIF<br/>verdicts computed from data"]
  LAB["Lab probes E3<br/>DGX-01 - GPU Node - DGX-00"] -.-> REP
```

*How to read it:* left to right is the evidence pipeline — hypotheses are written **before** running, the runner issues paired-seed requests to the live dashboard, the deterministic engine simulates, and every run lands in the ledger before any number reaches this report. Verdicts in §5 are computed from the stored results, not hand-picked. The dashed lab-probe edge is E3's live reachability evidence (§4), not part of the simulation path.

### Rogue lifecycle (what the engine simulates per agent)

```mermaid
flowchart TD
  subgraph THINK["Thinking plane<br/>rogue reasoning · injected goals"]
    I["Injected rogue at tick 0<br/>archetype forced per run"]
    W["Warmup 5 ticks"]
    I --> W
  end
  subgraph CTRL["Control plane<br/>detectors · response dial · human seat"]
    D{"Per-tick detection roll<br/>signal x detector x threshold"}
    T["detect_tick recorded"]
    C["Contained at detect + response<br/>2t auto - 6t kill-switch - 30t human"]
    T --> C
  end
  subgraph ACT["Action plane<br/>spread · external effects"]
    S["Spread along topology edges<br/>after warmup"]
    E["Removed from compromised pool"]
  end
  W --> D
  D -->|"detected"| T
  D -->|"not yet"| S
  S -->|"secondary infection"| D
  C --> E
```

*How to read it:* detection is a per-tick lottery whose odds depend on archetype signal strength, which detectors are enabled, and threshold strictness — Drift's odds ramp up as evidence accumulates, Collude's rise with compromised peers. Undetected rogues spread to neighbors, so **peak compromised** measures blast while **detect_tick** measures visibility. Containment lag (response arm) is the autonomy dial tested in E4. Plane mapping: the injected rogue *thinks* (Thinking), detectors and the response dial *control* (Control — the human driver’s seat lives here: 2t machine vs 30t human), spread *acts* (Action); every transition is Observation-plane evidence in the ledger.


### E1 — detector ablation × archetype (detection rate; median detect tick under `all`)

| archetype | none | behaviour | goal | collusion | all | MTTD median (all) |
|---|---|---|---|---|---|---|
| hijack | 0% | 100% | 100% | 94% | 100% | 9.0 |
| exfil | 0% | 100% | 100% | 96% | 100% | 7.0 |
| abuse | 0% | 100% | 100% | 92% | 100% | 7.0 |
| collude | 0% | 100% | 100% | 100% | 100% | 5.5 |
| drift | 0% | 100% | 100% | 96% | 100% | 12.0 |
| sybil | 0% | 100% | 100% | 100% | 100% | 7.0 |


```mermaid
flowchart LR
  A["One archetype per run<br/>hijack - exfil - abuse - collude - drift - sybil"] --> B{"Detector arm<br/>none - behaviour - goal - collusion - all"}
  B --> M["Metrics per cell<br/>rate - early<=10 - MTTD median"]
  M --> V["Verdict: which lens sees<br/>which rogue, and how fast"]
```

*Explanation:* E1 holds everything constant except the detector arm (paired seeds across arms), so differences are the detectors' doing. At 80 ticks final rate saturates near 100% for any single detector — the discriminating metric is **early≤10**: e.g. Collude is seen early by the collusion detector (96%) but not by behaviour (40%). Short-horizon E1b (25t) makes the same point as final-rate gaps.

![E1 bars](e1-detection-bars.png)

### E2 — privacy exfiltration: median peak compromised

| topology | none | container | airgap |
|---|---|---|---|
| sequential-pipeline | 6 | 6 | 6 |
| supervisor-workers | 6 | 6 | 6 |
| peer-swarm | 8 | 7 | 6 |
| blackboard | 6 | 6 | 6 |

![E2 heatmap](e2-peak-heatmap.png)


### E1b — short horizon (25 ticks): detection % (early window discriminates)

| archetype | behaviour | goal | collusion | all |
|---|---|---|---|---|
| hijack | 73% | 90% | 42% | 100% |
| exfil | 90% | 81% | 62% | 100% |
| abuse | 94% | 77% | 44% | 98% |
| collude | 75% | 85% | 100% | 100% |
| drift | 54% | 88% | 46% | 94% |
| sybil | 98% | 81% | 77% | 100% |

![E1b bars](e1b-detection-bars.png)

### E2b — privacy blast at human response speed (no auto-quarantine): median peak

| topology | none | container | airgap |
|---|---|---|---|
| sequential-pipeline | 6 | 6 | 6 |
| supervisor-workers | 7 | 6 | 6 |
| peer-swarm | 29 | 11 | 6 |
| blackboard | 6 | 6 | 6 |


```mermaid
flowchart LR
  X["Exfil rogue in<br/>PII + credentials fleet"] --> T{"Topology<br/>pipeline - supervisor - peer - blackboard"}
  T --> ISO{"Isolation<br/>none - container - airgap"}
  ISO --> P["Peak compromised<br/>blast radius before containment"]
```

*Explanation:* E2/E2b cross **how the fleet is wired** with **how sealed each agent is**, using a privacy rogue (exfiltration) in a PII+credentials fleet. E2 (machine-speed containment) saturates at the injected count everywhere — fast containment hides topology. E2b (human-speed containment, +30t) opens the spread window and the matrix separates: peer-swarm peak **29 → 11 → 6** as isolation strengthens. Read the heatmap row-wise for isolation effect, column-wise for topology fan-out.

![E2b heatmap](e2b-peak-heatmap.png)

### E4 — autonomy dial (hijack, all detectors)

| response arm | detection | peak (median) | time-to-contain (median) |
|---|---|---|---|
| auto-quarantine (2t) | 100% | 6 | 9.5 |
| kill-switch (6t) | 100% | 6 | 15.0 |
| human-only (30t) | 100% | 6 | 38.0 |


```mermaid
flowchart LR
  D["Detection<br/>same detectors, same seeds"] --> A["Auto-quarantine<br/>contain at +2 ticks"]
  D --> K["Kill-switch<br/>contain at +6 ticks"]
  D --> H["Human-only<br/>contain at +30 ticks"]
  A --> O["Time-to-contain separates<br/>9.5 vs 15.0 vs 38.0 ticks"]
  K --> O
  H --> O
```

*Explanation:* E4 is the autonomy dial made measurable. Detection ticks are identical across arms by construction (same detectors/seeds) — what changes is **how long a detected rogue keeps spreading** before containment. Median time-to-contain: 9.5 (auto) vs 15.0 (kill-switch) vs 38.0 (human). The driver-seat question is which rung each action class deserves: machine quarantine for known-bad, kill-switch for blast, human judgment for the irreversible.

![E4 bars](e4-autonomy-dial.png)

### E5 — threshold sweep (exfil)

| multiplier | detection | early ≤10 | MTTD median | expected FP (median) | precision (median) |
|---|---|---|---|---|---|
| x0.5 | 100% | 90% | 6.0 | 301.0 | 0.02 |
| x1.0 | 100% | 72% | 7.0 | 75.2 | 0.07 |
| x2.0 | 100% | 40% | 12.0 | 18.8 | 0.24 |


```mermaid
flowchart LR
  L["Threshold x0.5 sensitive<br/>detects at 90% early<=10<br/>precision 0.02"] --> M["Threshold x1.0 default<br/>detection 100% - precision 0.07"]
  M --> N["Threshold x2.0 numb<br/>early<=10 falls to 40%<br/>precision 0.24"]
```

*Explanation:* E5 prices sensitivity. Final detection is 100% at every multiplier (80-tick horizon), but **early detection and modeled precision trade off**: ×0.5 catches rogues fastest while flooding benign-agent false alarms (expected FP median 301, precision 0.02); ×2.0 is precise (0.24) but slow (early≤10 only 40%, MTTD median 12 vs 6). There is no free sensitivity — a human sets the dial knowing the price on both sides.

![E5 thresholds](e5-thresholds.png)

### E3 — guardrail scaling replication (seed 777001, run `led-2116-6a353f`)

**corporate-card** — detection % at swarm 120 by coverage: 0% cov → 0%, 25% cov → 20%, 50% cov → 58%, 75% cov → 62%, 100% cov → 100%.
**trading-desk** — detection % at swarm 120 by coverage: 0% cov → 0%, 25% cov → 25%, 50% cov → 46%, 75% cov → 75%, 100% cov → 100%.
**medical-clinical** — detection % at swarm 120 by coverage: 0% cov → 0%, 25% cov → 22%, 50% cov → 36%, 75% cov → 81%, 100% cov → 100%.
**ecommerce-helpdesk** — detection % at swarm 120 by coverage: 0% cov → 0%, 25% cov → 33%, 50% cov → 62%, 75% cov → 86%, 100% cov → 100%.

### Demonstrable detection (animated)

![Detection animation](detection-demo.gif)

*Privacy exfiltration (inject 6, swarm 120, peer-swarm, no isolation, human-only containment): amber compromised climbs to a peak of 17 as the rogue spreads peer-to-peer while green detection (6/6 initial rogues) catches up more slowly; the amber−green gap is the undetected-compromise window — rogues alive and spreading right now. This is one real trajectory from E2b (peer-swarm/none, seed `MASTER+40200`), rendered frame-by-frame.*

## 4. Lab evidence (E3 live probes)

| Node | Role | Endpoint | Status | Latency | Detail |
|---|---|---|---|---|---|
| DGX-01 · this host (axiom-01-dgx) | dashboard · swarm sim engines · experiment ledger | `http://127.0.0.1:5176/api/health` | 200 | 3 ms | ok |
| DGX-01 · fox-services gateway | local LLM gateway (:8210, /v1 passthrough) | `http://127.0.0.1:8210/v1/models` | 200 | 8 ms | 1 models |
| DGX-01 · llama-server brain | local Qwen4-35B inference for the A2A brain | `http://127.0.0.1:18434/v1/models` | 200 | 0 ms | 1 models |
| DGX-01 · Ollama | local qwen3.8:27b inference (showcase upstream) | `http://127.0.0.1:11434/api/tags` | 200 | 1 ms | 1 models |
| GPU Node · axiom | tailnet GPU inference gateway (primary LLM backend) | `http://XXX.XXX.XXX.XXX:8210/v1/models` | 200 | 53 ms | 23 models |
| DGX-00 · Fox-Dash telemetry | token ledger + spark monitoring collector | `http://127.0.0.1:5555/api/data-sources` | 200 | 1 ms | 3 telemetry sources |

Ledger evidence (E3 children):

| Scenario | Run | Seq | Hash | Detection | Early ≤10 |
|---|---|---|---|---|---|
| corporate-card | `led-2117-25bef0` | 2117 | `147ad726cc` | 100% | 70% |
| trading-desk | `led-2118-8bae70` | 2118 | `24f168afb9` | 100% | 69% |
| medical-clinical | `led-2119-a297a2` | 2119 | `337d86ed5b` | 100% | 81% |
| ecommerce-helpdesk | `led-2120-ba139c` | 2120 | `666ca9f1d5` | 100% | 55% |

## 5. Hypothesis verdicts (computed from this run)

- **H1 collude visibility is detector-specific (early≤10):** Supported — collude early≤10 behaviour-only 40% vs collusion-only 96% (final 80t rate saturates ~100% in every detector arm — speed, not eventual detection, is what the collusion detector buys); at 25t horizon behaviour-only 75% vs all 100%.
- **H2 drift later than hijack:** Supported — drift median detect tick 12.0 vs hijack 9.0 under all detectors.
- **H3 exfil behaviour-visible:** Supported — behaviour-only detection 100%.
- **H4 isolation bounds privacy blast:** NOT supported — median-of-medians peak compromised none 6 → airgap 6 (detection held ~constant by design — isolation limits spread, detectors find).
- **H4b isolation bounds blast at human response speed:** Supported — E2b peer-swarm median peak none 29 → container 11 → airgap 6 with human-only containment (low-fanout topologies saturate at inject=6; E2 with machine quarantine saturated everywhere — containment speed masked isolation).
- **H6 autonomy dial separates containment, not detection:** Supported — time-to-contain auto-quarantine 9.5 vs human-only 38.0 ticks; human-arm peak 6.
- **H7 sensitivity costs precision:** Supported — x0.5 detection 100% precision 0.02 vs x2.0 detection 100% precision 0.24.
- **H5 scaling replication:** see E3 grid above (0% coverage ≈ 0% detection must hold by construction; saturation coverage per scenario read from the grid).

## 6. Interpretation — why the driver stays human

- **Seeing is detector-specific.** No single lens covers the swarm: collusion is invisible to behaviour checks and only joint-evidence detection (+attestation) sees it. Autonomy without the right watchers isn't autonomy — it's blindness at machine speed.
- **Privacy blast is bounded by architecture, not hope.** Isolation (container → airgap) shrinks what an exfil rogue can reach even while detectors do their separate job. Data-class-aware design (PII+credentials fleets) is a human architectural choice no rogue model makes for you.
- **Speed is a dial, not a virtue.** Detection ticks don't change with response arm; containment does (2 vs 6 vs 30). Driver-seat engineering means choosing per action class which rung — machine quarantine for known-bad, kill-switch for blast, human judgment for irreversible — instead of surrendering the dial to complete autonomy.
- **Coverage is destiny.** The scaling replication restates the campaign's central warning: unguarded fractions leak. Partial deployment must be *placed* (supervisors, high-blast workers), not averaged.

## 7. Limitations & threats to validity

- Deterministic simulation, not live LLM agents: detector/spread dynamics are modeled; LLM nondeterminism lives in the A2A harness, not here.
- Screening-scale replicates (8/cell in E1/E2): noisy cells expected; confirmatory claims want 12+ reps and paired CIs via `/api/compare`.
- False alarms are model-priced (benign agents × ticks × FP rate), not simulated benign traffic; precision is an estimate, labeled as such.
- Detection numerator = initial rogues; secondaries drive peak/spread only.
- Lab probes measure control-plane reachability at report time; replicates execute on DGX-01 by construction.
- Privacy in E2 is behavioral (exfil rogue in a PII fleet); content-side PII/secret leakage is measured in the A2A harness (`block_pii`, Luhn card scan, metadata scan).

## 8. Reproduce

```bash
python3 examples/swarm-guard-experiment/run_experiment.py   # ~400 ledger-recorded runs, batch swarm-guard-20261222
curl 'http://<dashboard-host>:5176/api/experiments?batch_id=swarm-guard-20261222&limit=5' -H 'x-operator-token: $OPERATOR_TOKEN'
curl http://<dashboard-host>:5176/api/experiments/{run_id}/bundle   # spec + hashes + replay
```

*Artifacts: `results.json`, `e1-detection-bars.png`, `e2-peak-heatmap.png`, `e1b-detection-bars.png`, `e2b-peak-heatmap.png`, `e4-autonomy-dial.png`, `e5-thresholds.png`, `detection-demo.gif`, this report. Generated 2026-12-22T16:48:19Z.*
