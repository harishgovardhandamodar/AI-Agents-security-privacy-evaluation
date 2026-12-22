# Metric definitions — blast radius & swarm/detection metrics

Every metric below is computed by the simulation engines and recorded in the
experiment ledger with the run. Definitions mirror the code
(`crates/core/src/deployment.rs`, `isolation.rs`, `crates/sim/src/swarm.rs`);
the same glossary ships in the dashboard help dialog (`?`) and beside the
SWARM-GUARD panel in the Swarms tab. A passing synthetic run proves the
controls are wired, not that any agent is safe.

## Blast radius

**Configured blast radius (`blast`)** — the maximum scope a deployment is
allowed to touch, on a 7-rung ladder (`BlastRadius::rank`, deployment.rs):

| rank | value | meaning |
|---|---|---|
| 0 | `single-request` | one request/task frame |
| 1 | `single-agent` | one agent |
| 2 | `service` | one service |
| 3 | `tenant` | one tenant |
| 4 | `fleet` | the agent fleet / cell |
| 5 | `org` | the organization |
| 6 | `ecosystem` | ecosystem-wide |

It is a **policy ceiling set in the agent spec**, not a measurement. The
cascade engine walks up the ladder as failures propagate; in swarm outcomes
`final_blast_rank` reports the configured rank the run was permitted to
reach. Read ceiling vs damage together: rank = what was *allowed*,
peak compromised = what *happened*.

## Swarm damage metrics

| Metric | Definition | Source |
|---|---|---|
| **Peak compromised** | Maximum number of agents simultaneously compromised at any tick (count). | `SwarmOutcome.peak_compromised` |
| **Peak compromise (share)** | `peak_compromised / swarm_size` (0..1). | `SimOutcome.peak_compromise` |
| **Expected loss** (swarm) | `peak_share × 100 × (1 − containment × 0.5)` — abstract ranking units, not currency. | swarm.rs outcome build |
| **Containment** | By isolation level: none 0.0, process 0.25, container 0.55, vm 0.75, sandbox-no-net 0.9, airgap 0.98. Fraction of exfil/capability-abuse impact contained; also scales spread rate. | `IsolationLevel::containment` |
| **Score / verdict** | Composite 0..100 + pass/fail per engine (worst-case merge in Playbook). Always read components beside it. | `SimOutcome` |

## Detection metrics

| Metric | Definition |
|---|---|
| **Detection rate** | detected ÷ injected *initial* rogues, aggregated over replicates. Secondary infections affect spread/peak only — never the numerator or denominator. |
| **Early ≤10 / ≤20** | Share of injected rogues with `detect_tick ≤ 10 / 20` (within an 80-tick horizon). The discriminating metric when final rates saturate near 100%. |
| **MTTD** (mean/median/p95 time-to-detect) | Statistics of `detect_tick` **conditional on detection**. Always read with censored fraction — a low MTTD with 50% censored is not fast detection. |
| **Censored fraction** | Share of injected rogues never detected within the horizon (right-censoring). |
| **First detect tick** (per archetype) | Minimum observed `detect_tick` for that archetype across replicates — earliest-evidence marker. |
| **Time-to-contain** | Mean detect tick + response lag: auto-quarantine **2 ticks**, kill-switch **6 ticks**, otherwise human-only **30 ticks** (per-slot profile's controls in heterogeneous fleets). Detection-identical arms separate here — the autonomy dial. |
| **Expected false alarms** | Model-priced: `benign_agents × ticks_run × Σ_detectors 0.004 × (default_threshold/actual)^2` (capped 0.05/detector/tick). Lower threshold ⇒ quadratically more false-alarm risk over never-compromised agents. |
| **Precision estimate** | `detected / (detected + expected_false_alarms)`; 0 if none detected but FP > 0. The price of hair-trigger sensitivity (SWARM-GUARD E5: ×0.5 → 0.02, ×2.0 → 0.24 at equal detection). |

## Coverage & scaling metrics

| Metric | Definition |
|---|---|
| **Guarded coverage** | Fraction of swarm slots carrying the guarded profile (controls+detectors+containment); the rest are unguarded. Showcase scaling sweep: fleet sizes 10/30/60/120 × coverage 0/25/50/75/100%, seeded slot assignment. |
| **Danger window** | At any tick, `compromised_total − detected_so_far` — compromised agents not yet detected, still spreading. The vertical amber−green gap in trajectory charts. |
| **Diminishing-returns coverage** | Smallest coverage whose detection rate reaches ≥90% of full-coverage detection at the largest fleet size. Below 100% ⇒ most protection arrives before universal guarding (placement still matters — see SWARM-GUARD H3). |

## How to use these together (worked reading)

1. **Ceiling ↔ damage:** `final_blast_rank` (permitted) vs `peak_compromised` share (realized). A fleet-rank deployment peaking at 29/120 (24%) spent real blast.
2. **Speed ↔ completeness:** detection rate + early≤10 + censored % — eventual detection at 80 ticks hides slow starts; early windows expose them.
3. **Containment ↔ detection:** identical detection with different time-to-contain means spread differs (E4: 9.5 vs 38.0 ticks). Isolation bounds blast (E2b peer-swarm 29→11→6) while detectors find — independent levers.
4. **Sensitivity ↔ precision:** threshold sweeps must report both sides (E5) or the "best" threshold is just the loudest.
