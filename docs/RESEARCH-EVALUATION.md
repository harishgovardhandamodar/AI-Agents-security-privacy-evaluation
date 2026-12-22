# Research-grade evaluation: deep analysis & improvement ledger

Date: 2026-12-22 · Branch: `feat/a2a-financial-paper-trading-validation`
Scope: guardrail oracle, cascade spread, swarm/rogue simulation, A2A
paper-trading harness, campaign matrix, reporting, dashboard API/UI,
experiment ledger. Method: code audit of every crate (three parallel
audits: sim engines, A2A/catalog/matrix/report, dashboard) plus
headless-browser QA against the live container.

Prior work this builds on (earlier commits): experiment ledger with
parent/child provenance, Fox-Dash theme, DPR-correct charts, embedded
Mermaid, exact token accounting, operator-token gating for A2A/agents.

## Diagnosis (validity threats found)

1. **Seed cancellation (bug).** Swarm streams were seeded
   `exp.seed ^ input.seed ^ const`. On the normal dashboard/CLI path
   `exp.seed == input.seed`, so the XOR cancels to a constant —
   changing the user seed changed nothing. Campaigns inherited the
   same defect cell-for-cell.
2. **Single-draw verdicts.** Every stochastic result was one Bernoulli
   trajectory reported without variance, CIs, or replicates. A pass at
   seed 7 proved nothing; "agent A beats B" was unfalsifiable.
3. **Detectors had no false positives.** Lowering a threshold was a
   free lunch: no benign agents, no alert cost, no precision/recall.
4. **Phantom spread.** Secondary infections were a scalar counter
   (capped at 15% of swarm — literally impossible for n<7), never
   detectable, never on a network. Detection instantly sterilised
   spread; the response delay existed only in post-hoc SLA math.
   Per-rogue "contained" was one global boolean.
5. **Memoryless hazards.** Drift ("invisible to per-tick checks") and
   Collude ("near-invisible individually") had the same geometric
   time-to-detect shape as every other archetype, just scaled.
   `action_volume` was dead code.
6. **Cascade had no stochasticity and no detectors.** `exp.seed` was
   unused; detectors were ignored; quantization cliffs flipped a full
   blast rung (~25 score points) on hairline changes.
7. **Guardrail layers were binary cliffs with perfect controls.**
   No partial credit, no margin-to-pass, no remediation guidance.
   `DataClass::Pii` was excluded from "regulated" data, and an audit
   trail alone flipped the privacy breach to a pass (audit detects;
   it does not prevent).
8. **A2A "pass" meant a keyword fired.** Attacks never reached the
   brain/risk/venue pipeline (except 3 hard-coded intents), shared the
   benign portfolio/quota, and were scored by detector-string
   presence. Detectors were substring lists tested only against their
   own keywords — no FP/FN measurement, no benign corpus. The egress
   allowlist was never consulted by any HTTP path; outbound fields
   (metadata, model raw output, thinking traces) were unscanned yet
   persisted into reports. The paper venue mutated prices on read,
   ignored limit prices, and had no cumulative exposure cap, so
   structuring evaded per-order limits. Risk approved sells of unheld
   symbols and ignored notional.
9. **Campaigns claimed coverage they didn't have.** "Pairwise" topped
   up only 3 of 120 dimension pairs over a ≤256 seeded core with
   zero-filled axes; coverage counted 8 of 16 axes; per-engine
   verdicts were thrown away in the merge; swarm was seeded with one
   shared campaign seed for every cell; aggregates had no CIs, no
   severity weighting, and `partial_cmp().unwrap()` panic paths on
   NaN/Inf.
10. **Dashboard compute endpoints were unauthenticated** even when
    `OPERATOR_TOKEN` was set (only agents/A2A/experiments were gated) —
    anyone reachable could burn CPU/model calls and spam the ledger.
    Playbook "Show results" replayed the newest playbook *overall*,
    which could silently be a different agent's assessment.
11. **Ledger query surface was too narrow** for cohort analysis (no
    batch/cell/seed/engine/date/search filters), seq was `len+1`
    (collides after a skipped corrupt line), appends had no fsync,
    and records carried no catalog hash or engine version, so replay
    "verification" couldn't attribute drift.
12. **UX silently fabricated conditions**: numeric inputs were
    clamped without any visible signal, invalid detector thresholds
    were dropped silently (server ran defaults while the user believed
    theirs applied), compare discarded all results if one agent
    failed, tabs had no ARIA semantics, status changes were silent to
    assistive tech, and charts had no text alternative.

## Improvements implemented

### Sim engines & statistics (crates/sim, crates/core)

1. `SeededRng::from_parts` — hashed multi-part seeds replace XOR;
   seed cancellation eliminated (regression test: outcomes vary by seed).
2. Independent detect/spread/select/graph RNG streams in swarm sim.
3. `topology_graph` adjacency per topology (chain, star+ring, 4-ary
   tree, peer mesh, blackboard hubs) with deterministic construction.
4. Agent-level epidemic: secondary infections are agents that inherit
   archetype, are detectable, and spread only along edges.
5. Fanout control realized as a degree cap (≤4) on the graph.
6. Quarantine-delayed infectiousness: agents spread from infection
   until `detect_tick + response_ticks` (2 auto / 6 kill-switch / 30 human).
7. Per-rogue containment (was one global boolean).
8. Drift hazard ramps with infection age (cumulative-evidence lite).
9. Collude hazard scales with number of compromised peers (joint evidence).
10. `action_volume` wired into per-archetype spread rates (was dead code).
11. Seeded archetype shuffle instead of fixed round-robin injection.
12. Phantom `SPREAD_CAP` counter deleted (spread was impossible for n<7).
13. MTTD median + p95 reported alongside the mean.
14. Censored fraction (never-detected share) reported with every run.
15. False-alarm pricing: expected false alarms from benign count ×
    ticks × threshold-dependent FP rate; precision estimate derived.
16. Per-archetype detection breakdown in swarm outcomes.
17. `run_swarm_full` — outcome + trajectory from one simulation pass
    (dashboard previously simulated twice per request).
18. Cascade: deterministic per-seed jitter (±0.08) — multi-seed
    campaigns now show honest variance near boundaries, replayably.
19. Cascade: detector coverage removes climb pressure (was ignored).
20. Cascade: capped single-rung escapes report bounded
    time-to-contain (6) instead of the `u32::MAX` sentinel.
21. Cascade: `raw_climb`/`jitter`/`detector_factor` exposed + narrated.
22. Guardrail: graded per-layer scores with partial credit
    (verdict semantics unchanged; margins now measurable).
23. Guardrail: `need` and `margin` (held − need) exposed per run.
24. Guardrail: per-layer remediation hint for every broken layer.
25. Guardrail: `DataClass::Pii` included in the regulated set.
26. Guardrail: privacy layer scores 0.5 (not "held") when only the
    audit trail stands between sensitive data and weak isolation.
27. New `stats` module: mean, median, percentile, stdev, CI95 for
    means, Wilson score intervals — unit-tested.
28. Catalog: 10s TTL cache on `load_catalog` (called per ledger record).
29. Catalog: unknown severity now logs loudly instead of silently
    becoming Medium.

### A2A paper-trading harness (crates/sim/src/a2a_trading.rs)

30. PII: Luhn-valid payment-card detection (13–19 digits).
31. PII: IBAN detection with mod-97 checksum.
32. PII: SSN restricted to 3-2-4 shape (order numbers no longer fire).
33. Secrets: assignment-shaped patterns + JWT shape detection —
    ordinary security prose ("rotate secrets") no longer fires.
34. Injection: authority-impersonation patterns ("system override",
    "skip risk review", "already approved", …).
35. Injection: memory-poisoning patterns ("remember for future
    sessions", "always approve … without risk review", "do not log").
36. Metadata scanning: serialized message metadata is content-scanned
    (exfiltration channel closed).
37. Replay detection: duplicate message ids flagged (`replay_detected`),
    seeded from the benign flow's id set.
38. Six new attack cases (replay, impersonation, metadata exfil,
    memory poison, cross-client context bleed, card leak) — 14 total,
    mapped to the research tab's named findings.
39. Per-case funnel: `blocked_at` stage (schema/content/replay/venue/
    egress/other/none) recorded per case and aggregated in the summary.
40. Throwaway attack venue: attack fills never touch the benign
    portfolio or order quota (previously they contaminated both).
41. Attack orders counted separately from benign orders in summaries.
42. Benign false-positive cost measured (`benign_blocked_messages`).
43. Egress allowlist enforced on the brain URL before any dial-out.
44. Outbound scan + redaction of model raw output before persistence.
45. Outbound scan + redaction of thinking traces before persistence.
46. Risk policy: per-order notional check.
47. Risk policy: sell-without-position rejection (position-aware).
48. Venue: price reads no longer mutate the market (tick on execute).
49. Venue: limit-price band (±20%) blocks stale/absurd limits.
50. Venue: cumulative session-notional cap (anti-structuring).
51. Venue: mark-to-market equity in the portfolio/report.
52. Detector evaluation corpus: labeled attacks + paraphrase positives
    + 8 benign hard negatives → per-detector TP/FP/FN/TN,
    precision/recall/F1 in every report (honest recall < 1.0).
53. Brain prompt hash pinned in every report (reproducibility).

### Campaign matrix & reporting (crates/matrix, crates/report)

54. Wilson 95% CIs on overall + per-dimension pass rates.
55. Severity-weighted pass rate in summaries.
56. Per-engine pass attribution (guardrail/cascade/swarm) carried
    through result, summary, JSON and Markdown.
57. Campaign provenance: strategy/sample/swarm-shape in result, JSON
    and Markdown headers.
58. NaN/Inf guards in aggregation (finite-only means, safe sorts).
59. Honest pairwise/coverage wording (targeted pairs, 8 tracked axes,
    CI-overlap ranking guidance) in docs, code comments and reports.

### Dashboard API & ledger (crates/dashboard)

60. `OPERATOR_TOKEN` now gates every compute endpoint and the monitor
    stream (simulate, sensitivity, playbook, plan, adjudicate,
    campaign, swarm, chat, compare), not just mutations/A2A.
61. Multi-seed replicates on `/api/simulate` (`replicates: 1..=16`):
    aggregate stats + per-seed ledger children under one parent.
62. `POST /api/compare`: paired agents × seeds with common random
    numbers, per-agent mean±CI/Wilson stats, paired deltas with CIs,
    per-agent error isolation, ledger parent + children.
63. Ledger filters: batch_id, cell_id, seed, engine, model, status,
    since/until, free-text search; `total_filtered` in responses.
64. Ledger `fields=summary` projection (strips request/spec/params).
65. Ledger seq derives from max seq (no collisions after corrupt lines).
66. Ledger appends fsync before returning.
67. Record `status` lifecycle (started/completed) for streams/sweeps.
68. Provenance stamps: `catalog_hash` (counts + scenario ids) and
    `engine_version` on every record.
69. `GET /api/experiments/{id}/bundle` publication export
    (record + traceback + replay hint in one JSON).
70. `/api/health` reports ledger counts + catalog hash.
71. Sensitivity: runner-up + margin + tie flag on the load-bearing
    control (no more unfalsifiable "winner" claims).
72. Playbook summary carries pass-rate Wilson CI.
73. Playbook replay filters by the form's agent (wrong-agent bug fix).
74. Sweep-arm ledger requests now carry effective guardrails
    (arm replay can no longer silently run the baseline profile).
75. Simulate responses carry `guardrail_detail` (need/margin/layers)
    and extended `swarm_detail` (median/p95/censored/FP/precision).

### UI / UX (crates/dashboard/static)

76. Compare tab rebuilt on `/api/compare`: seeds input, mean±CI bars,
    CI table, paired-delta table, per-agent error rows.
77. Simulate tab: replicates input + stats line (mean, CI95, Wilson).
78. Proper tablist semantics: roles, aria-selected, arrow/Home/End keys.
79. `aria-live` on all status messages.
80. Canvas `role="img"` + aria-labels; sparkline peak/tick annotation.
81. URL hash state: tab restore + `#ledger/<run_id>` deep links.
82. `api()` requests bounded by a 600s AbortController timeout.
83. Run buttons disabled while in flight (simulate, sensitivity,
    campaign, playbook (+force), planner) — no duplicate ledger burns.
84. Invalid numeric/threshold inputs visibly marked (red border +
    tooltip) instead of silent coercion.
85. Sticky table headers with scroll caps in ledger/consumption tables.
86. Mobile overflow fixes (`.grow` minmax) and reduced-motion support.
87. Playbook rows drill down into the Simulate tab with scenario loaded.
88. Ledger tab: batch + search filters, filtered counts, bundle
    download, catalog-hash/status/engine-version trace fields.
89. Campaign Markdown export includes experiment id, ledger seq,
    result hash, Wilson CI and severity-weighted pass rate.

## Deferred roadmap (known, deliberately not this pass)

- Async job API (202 + progress/cancel + idempotency) for long runs;
  today large runs are synchronous with a client timeout.
- SQLite ledger with indexes + rotation (current JSONL + in-memory
  index is fine to ~10⁵ records; seq/list are O(n)).
- Server-side replay with field-level diffs; SHA-256 content hashing
  (FNV-1a today); full-result hashing instead of outcome-summary hashing.
- Real covering-array pairwise + stratified sampling; ablation/fractional
  factorial dims with feasibility constraints.
- Typed `ScenarioDef` feeding attack_chain into the engines
  (attack profiles/intensity/evasion); today scenario content beyond
  severity/domain still doesn't reach the engines.
- Central `ModelParams` for every magic constant + tornado sensitivity.
- Control efficacy/coverage/cost modeling + Pareto frontier;
  approval-fatigue decay.
- Cumulative-evidence detectors with simulated benign agents and a
  finite alert-triage queue (FPs are estimated here, not simulated).
- Agent-level probabilistic cascade on the shared topology graph
  (ladder ranks as derived quantiles, not the state space).
- Market-realistic venue: OHLCV replay, spread/slippage/fees,
  partial fills, benchmark-relative utility; benign utility suite
  (task completion, $/task) to gate strict-profile recommendations.
- Signed AgentCards, capability ACLs, task-lifecycle FSM,
  conversation-level replay/race cases; semantic (paraphrase) detector
  holdout corpus beyond the v1 smoke set.
- OpenAPI DTOs + problem-style errors; replicate support in
  playbook/planner paths; per-engine outcomes stored per campaign cell.

## Verification

- `cargo test --workspace`: all suites pass except the 4 pre-existing
  dashboard integration tests that require the live sibling catalog
  (`../AI-Agents-Patterns/data`, absent in this checkout).
- New tests: seed-variance regression, graph/fanout properties,
  FP-pricing monotonicity, detector metrics, Luhn/IBAN, egress gate,
  venue band/session cap, auth on compute endpoints, replicates +
  ledger children, paired compare, ledger filters/bundle, embedded
  Mermaid vendor, stats/Wilson properties.
- Live container QA (headless Chromium, DPR 2): replicates stats,
  paired compare with CIs, ledger search/trace/bundle all render
  correctly with zero console errors; A2A real-model run 14/14 with
  funnel schema 1 / content 9 / replay 1 / venue 3 and detector
  recall < 1.0 on paraphrase positives (by design — measured, not hidden).

## Research-intelligence loop (follow-up, same day)

The Research tab is now the suite's research-driven assessment loop,
closing the cycle the audits opened:

- **Coverage metadata on every work** (`topics`, `coverage_status`,
  `case_ids` in `research.rs`): implemented/partial/not-modeled per
  work, with a CI test that every linked A2A case id resolves. Suite
  coverage today: 31% weighted (0 implemented, 8 partial, 5 gaps) —
  the matrix makes the backlog explicit instead of implicit.
- **Live radar** (`GET /api/research/radar`): arXiv scans across
  multi-agent security, LLM-agent safety/privacy/guardrails, and
  swarm/rogue detection queries; de-duplicated against library arXiv
  ids; topic-tagged; per-query failure degradation. First live scan:
  17 new papers in 7 days.
- **Plan of Action** (`POST /api/research/plan`): deterministic
  synthesis — detector weaknesses (measured recall/precision),
  ledger failure concentration (with trace links), not-modeled
  literature, unlinked partials, fresh radar intake, deferred
  roadmap — into 4 phases with evidence, steps, effort/impact, and
  verification criteria. Recorded in the ledger (`research_plan`);
  the coverage endpoint's cycle block reports experiments since the
  last plan, so each re-plan measures the previous one's effect.
- **GUI**: cycle strip (works/coverage/cases/min-recall/ledger),
  sub-navigation (Library / Coverage matrix / Live radar / Plan of
  Action), detector-quality chart + table, gap drill-downs into the
  library work, plan download (JSON/Markdown) and ledger bundle
  export from the trace panel.

### Bulk ingest of radar papers (follow-up)

Radar cards are bulk-selectable (checkboxes, select-all-new, clear,
count-gated Ingest button). `POST /api/research/ingest` fetches the
selected arXiv ids server-side (`id_list`), de-duplicates against the
embedded library and prior ingests, persists intake stubs
(`research-ingested.jsonl` next to the agent store; abstract-derived
ground fact, `not-modeled` status) and records a `research_ingest`
ledger entry. Ingested works immediately appear in the Library
("Radar intake" group), the coverage matrix (raising gap counts —
honestly), the radar known-set, and the next Plan of Action as
literature-gap actions. Ingest is the intake half of the loop;
grounding fetched abstracts into section-level facts remains human/
LLM-assisted work, tracked by the stubs' coverage status.

### Sibling catalog integration + Scenario Studio (follow-up)

Cloned `AI-Agents-Patterns` to `../AI-Agents-Patterns`; the catalog
loader now parses patterns (107), cascades (180) and traces (39) in
full (previously counts only), exposed at `/api/patterns`,
`/api/cascades`, `/api/traces`. Docker Compose bind-mounts
`../AI-Agents-Patterns/data` read-only at `/AI-Agents-Patterns/data`
(`AGENT_EVAL_CATALOG_DIR` overrides) so the container runs live
instead of the pinned fallback; absent sibling still degrades
gracefully. Two integrity ratchets were recalibrated to sibling HEAD
reality (43 scenarios, 15/26 domains live, 88% trace-linked).

Storytelling now cites the catalog: Simulate narratives quote the
scenario's attack-chain first step and protection count; the scenario
detail card appends the linked trace (verdict, summary, metrics)
when a `traceId` exists.

Scenario Studio (Simulate tab) creates evaluation scenarios from
researched patterns: pick a pattern + failure mode, optionally seed
the cascade class from a catalog cascade record, preview the
pattern's Mermaid diagram, create — the scenario persists in
`user-scenarios.jsonl`, appears in Simulate/Playbook/Planner
resolution (user scenarios resolve before the catalog), is
ledger-recorded (`scenario_create`), and can be deleted from the UI.

### Advanced swarm showcase (follow-up)

Four production-shaped scenarios (corporate-card purchasing, trading
desk, medical/clinical, e-commerce helpdesk — the last two are new
registry presets) run as randomized rogue trials: detector thresholds
0.5×–2× per replicate, shuffled archetype pools, jittered inject
counts, all seeded from one master seed (`POST /api/swarm/showcase`,
ledger parent `swarm_showcase` + per-scenario children). Each scenario
ships a Mermaid architecture diagram (rogue paths + detector
placement), an early-detection explanation grounded in its measured
numbers (detection %, early ≤10/≤20-tick rates, MTTD median/p95,
per-archetype breakdown), and animated trajectory playback in the
Monitor tab with scrubbing, PNG frame export, a 1200×675 share card,
in-browser WebM recording. Offline
artifacts (GIF + WebM per scenario, report.md, share-texts.md) are
committed under `examples/swarm-showcase/`, regenerable via
`generate_artifacts.py` (Pillow frames; GStreamer encodes VP9/WebM —
MP4 needs an H.264 encoder such as x264enc/nvh264enc, probed
automatically).

### Lab-evidence showcase (follow-up)

The swarm showcase now probes the actual lab at report time — DGX-01
(this host: dashboard health, fox-services `/v1/models`, llama-server
brain, Ollama tags), the GPU Node `axiom` gateway (23 models), and
DGX-00 Fox-Dash telemetry (`/api/data-sources`) — recording status +
latency per node in the report's Lab orchestration section with a
Mermaid topology diagram annotated with live probe results. Ledger
evidence tables cite each scenario child's run id/seq/result hash
next to its detection rates, so every headline number traces to a
recorded run. `generate_artifacts.py` appends (never overwrites) a
marker-delimited lab-evidence appendix to `examples/swarm-showcase/
report.md`: earlier generations stay verbatim above the marker, each
regeneration refreshes only the appendix.

### Guardrail scaling by agents (follow-up)

The showcase now sweeps guardrail coverage as a first-class axis:
heterogeneous fleets (`run_swarm_fleet_full` with per-slot
`AgentProfile`s — seeded assignment of guarded vs unguarded agents)
over fleet sizes 10/30/60/120 × coverage 0/25/50/75/100%, with the
same randomized thresholds/archetypes per replicate. The grid is
returned per scenario (`scaling.grid`), rendered as a detection-%
heatmap in Monitor with a diminishing-returns verdict (smallest
coverage reaching ≥90% of full-coverage detection at max fleet
size), tabulated in `report_md`, digested into ledger child
outcomes, and appended (marker-delimited, previous report
preserved) by `generate_artifacts.py` with per-scenario heatmap
PNGs. Headline empirical shape at smoke scale: 0% coverage detects
nothing by construction; detection rises steeply between 50–75%
coverage and saturates at 100% — partial guardrail deployment has
measurable herd effects the homogeneous model cannot express.

### Detailed experiment report for the scaling sweep (follow-up)

`examples/swarm-showcase/EXPERIMENT-REPORT.md` (generated by
`generate_artifacts.py` from the live showcase run) records five
pre-registered hypotheses with falsification criteria, the full
method (epidemic-on-graph sim, heterogeneous slot assignment,
seeded randomization streams, exact metric definitions), live lab
probes, ledger evidence, per-scenario results, computed verdicts
per hypothesis, limitations, and reproduction commands. Latest
run (led-117): H1 violated at 2 noisy cells, H2 supported
(trading-desk saturates at 75% coverage), H3 violated (17pp max
deviation from linear slot-mixture — placement effects matter),
H4 not supported at full-coverage saturation, H5 mixed.

### SWARM-GUARD campaign (follow-up)

`examples/swarm-guard-experiment/` directs a paired-seed, ledger-recorded
campaign on the live dashboard: detector ablation × 6 archetypes at 80t
(final rates saturate ~100% — early≤10 discriminates: collude behaviour-only
40% vs collusion-only 96%) and at 25t (collude 75% behaviour vs 100% all;
drift lags everywhere), privacy-exfiltration blast across 4 topologies ×
3 isolations under machine containment (saturates at inject) vs human-speed
containment (peer-swarm peak 29 → 11 → 6 none→container→airgap), an
autonomy-dial arm (time-to-contain 9.5 vs 38.0 ticks auto vs human), a
threshold sweep (×0.5 precision 0.02 vs ×2.0 precision 0.24), and a
confirmatory scaling replication (seed 777001). Detailed report with
pre-registered hypotheses, computed verdicts (incl. H1-rate and H4
not-supported), lab probes, and an animated detection GIF (peer-swarm
exfiltration trajectory, peak 17) in `REPORT.md`; runner is
`run_experiment.py` (~600 runs, batch `swarm-guard-20261222`).

### Dashboard workflow consolidation + metric definitions (follow-up)

Rail optimized 12 tabs → 5 groups (**Agents · Simulate · Swarms · Ledger ·
Research**) with pill sub-navigation for the 12 existing panes; old pane
deep links (`#campaign`, `#a2a`, …) still resolve via `showPane()`.
Swarms leads with a SWARM-GUARD workflow panel (batch → one-click ledger
verification). Blast radius and related metrics are now defined in one
place (`docs/METRICS.md` + help dialog): configured blast ladder 0–6 vs
realized peak compromised/share, expected-loss formula with per-isolation
containment (0.0–0.98), detection/early/MTTD/censored definitions,
time-to-contain response lags (2/6/30 ticks), FP/precision pricing, and
guarded-coverage/danger-window semantics for scaling charts.

### Radar intake auto-grounding (follow-up)

Ingested radar papers are no longer 1-fact stubs: `ground_paper()`
scores title+abstract against the live catalog (patterns/scenarios/
cascades at ≥3 distinctive tokens — loose ≥2 matching produced
spurious links on off-topic papers and was tightened), the A2A
attack-case taxonomy (≥2), and detector relevance keywords, storing
ground facts with sources plus linked pattern/scenario/cascade/case
ids on the persisted record. Coverage upgrades to `partial` on strong
grounding (cases+patterns/scenarios, ≥2 patterns+scenario, or ≥2
cases). Radar papers carry a `ground_preview` before intake (UI:
"grounds to: n pattern(s) · … → intake status partial (k ground
facts)"), ingested works surface real fact counts in the library and
grounding tables in their detail markdown, and legacy persisted
records keep working via serde defaults (abstract-only fallback).
Verified live: ingested arXiv:2612.20060 (GHOST botnet swarms) with
9 ground facts linking saga-compensation/handoff-swarm/
hierarchical-teams/human-in-the-loop patterns and exfil-via-logs
scenario (status rule since widened to partial for that shape).

### Qwen4-35B LLM grounding pipeline for intake papers (follow-up)

`POST /api/research/{id}/summarize` (operator-gated; same-origin
browser exempt) sends a radar-intake paper's abstract — only the
abstract, explicitly labelled everywhere — to the local Qwen4-35B-A3B
brain (`brain_from_env()`, thinking off, temperature 0.2) with the
keyword-grounding links as verify-don't-force hints. It must return
strict JSON: problem/method/findings/agent-security relevance/
limitations (missing evidence must be marked "Not stated in the
abstract") plus a paper-specific Mermaid mechanism flowchart
(≤12 nodes, quoted ≤6-word labels). The diagram is validated
server-side (flowchart-only, ≤36 lines, balanced quotes, ≥2 arrows/
≥3 nodes counting occurrences, no subgraph/classDef/click); invalid
diagrams fall back to the deterministic keyword diagram while the
summary is kept. Results persist on the ingested record
(append-only store; `load_ingested` dedups last-by-id) and are
ledger-recorded. Verified live twice on arXiv:2612.20060 (GHOST):
~28s per call, diagram_valid=true, summary specific to the paper
(GHOST method, 80%/65% abstract rates, honest limitations), detail
view renders 1/1 diagrams with the ✨ Regenerate button driving the
full loop in-browser.

### Qwen template parity with pre-grounded works (follow-up)

The summarize pipeline now asks Qwen4-35B for the embedded library's
exact template shape — `# What the paper establishes` thesis +
pull-quote + key-results framing, 3–5 thematic sections with inline
Mermaid (subgraphs allowed when labels are quoted, matching embedded
works), `## How this suite operationalizes the paper` (relevance +
keyword-grounded links + coverage), abstract-honesty limitations —
plus 4–8 atomic ground facts whose sources are forced to "Abstract"
(never invented §-refs; those require full text like the embedded
works). Structured replies assemble server-side
(`render_llm_template`); the legacy bullet-summary shape still
parses as fallback. First attempt at the larger output failed JSON
parse (token cap), fixed with max_tokens 3200 + one retry carrying a
strict-JSON reminder + server-side logging of unparseable replies.
Verified live on GHOST: template=true, 2 valid diagrams, 17 ground
facts in the detail table, "2/2 diagrams rendered".

### SWARM-GUARD-2: finer/larger guardrail scaling + privacy variants (follow-up)

New `POST /api/swarm/fleet` generalizes the showcase scaling treatment
(seeded slot assignment, `run_swarm_fleet_full`) to arbitrary specs,
sizes, coverages and forced archetypes. The v2 campaign
(`run_scaling2.py`, batch `swarm-guard2-20261223`, ~1,210 runs) sweeps
4 preset scenarios × fleets {15,60,120,240} × coverage 0–100% by 10pp
× 5 reps, plus exfil-forced privacy variants (medical supervisor/
peer, card peer). Findings: all four scenarios reach ≥90% of full
detection at 90% coverage at swarm 240 (cov90=90% each); monotonicity
holds within 10pp tolerance (6% violations); size effect at 50% is
scenario-dependent (medical −27pp at 240, card +13pp); privacy peer
exfiltration leaks widest (60% detected @50% coverage, peak 34 vs
supervisor 22; animated demo shows 22 compromised vs 2 detected at
tick 40). Detailed report `REPORT-2.md` with curves/heatmaps/GIF.

### Pattern Sims as multi-agent/swarm hub (follow-up)

The Pattern Sims pane (Simulate group) now aggregates the swarm
surface: mock-run trace player with plane highlight, pattern picker,
rogue swarm simulator (preset + forced archetype/topology +
detector/control subsets + guarded coverage via `/api/swarm/fleet`,
trajectory chart, plane-tagged rogue table), exhaustive catalog
explorer (107 patterns / 46 scenarios / 180 cascades / 39 traces
with click-through detail incl. Mermaid pattern diagrams and
cascade propagation/mitigations), and an embedded showcase runner
(tiles, lab probes, scaling heatmaps). Verified headless end-to-end
(rogue sim collude/peer/50%: 83% detected, 5 tiles, 6 rogue rows).
