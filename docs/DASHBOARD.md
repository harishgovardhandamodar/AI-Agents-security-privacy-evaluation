# Dashboard — load agents, simulate, monitor

Single binary (`agent-eval-dashboard`, UI embedded — no static dir needed in
the image), or via the CLI: `agent-eval serve --port 5176`.

```bash
cargo run -p agent-eval-dashboard -- --port 5176
# or
agent-eval serve --port 5176
# docker
docker compose up -d --build   # -> http://localhost:5176
```

Configuration is all environment (see `.env.example`); CLI flags override
`HOST` / `PORT` / `AGENT_STORE`.

**Theme:** the UI uses the fox-dash theme from `../FoxServicesSparkDash`
(design tokens + sidebar rail shell, amber accent). The rail-foot theme
switcher picks dark / light / white / oled / auto (system); the preference is
stored under the same `foxdash-theme` localStorage key Fox-Dash uses, and
applied before first paint.

## Pages

The rail has **6 groups** (optimized from 12 tabs); each group's panes sit
behind the pill sub-navigation at the top of `<main>` (deep links to old
pane ids like `#campaign`/`#a2a` still resolve). Group → panes:
**Agents** (Agents · Model & backends) · **Simulate** (Simulate · Pattern Sim · Pattern Sims (Multi-Agents & Swarms) · Planner ·
A2A Paper Trading) · **Swarms** (Monitor & showcase · Swarm Lab · Campaign · Playbook) ·
**Test Bench** (top-level extension tab, shown only when the private `../crypto-test-bench` sibling is discovered) ·
**Ledger** (Experiment Ledger · Consumption) · **Research** (Research ·
Design docs). Metric definitions (blast radius and related swarm/detection
metrics) live in `docs/METRICS.md` and the in-app help dialog (`?`).
The Swarms tab leads with the **SWARM-GUARD workflow panel** (hypothesize →
paired batch → verify ledger hashes → read verdicts) with one-click
ledger-batch lookup for campaign batches.

| Tab | What it does |
|---|---|
| Agents | Load agent specs (JSON, validated), list/delete, reset the presets (unmanaged-baseline, detect-only, guarded-fleet, card-purchaser, finance-settlement-fleet). Registry persists to `AGENT_STORE` (`./data/agents.json` in compose). Every row also has a **diagram** button rendering that agent's spec as a Pattern-Sims-style concept flow — nodes tagged by plane (Thinking: the agent; Control: controls+detectors; Action: inputs/output) — with plain-language explanations, plus bridges into Simulate and Pattern Sims. The tab leads with a **plane-architecture card** (Thinking · Control · Action · Observation Mermaid with per-plane threats/defenses/metrics; see `docs/PLANES.md`). |
| Simulate | Pick a loaded agent + scenario → guardrail + cascade + swarm verdict, score gauge, blast ladder, trajectory sparkline, rogue table, SLA state. Compare mode + sensitivity sweep included. |
| Pattern Sim | Sibling-catalog mock-run player (AI-Agents-Patterns Live View parity): 39 traces from `/api/traces` with Mermaid flow diagrams, typed step player (play/step/back/reset + speed), synchronized event log and metric chips. Bridges: **Run this scenario in the eval engine** loads the trace's scenario id into Simulate and runs it (design-time replay vs engine measurement, labelled as such), and a **pattern picker** (107 patterns via `/api/patterns`) that hands the pattern to the Scenario Studio. Catalog mock runs are labelled design-time replays, never engine results. Pattern Sims (Multi-Agents & Swarms) is the companion collection in the same pane group: **rogue swarm simulator** (preset × forced archetype/topology × detectors/controls × guarded coverage via `/api/swarm/fleet`, with trajectory chart, plane-tagged rogue table, ledger chip), an **exhaustive catalog explorer** (107 patterns with diagrams, 46 scenarios with attack chains, 180 cascades with propagation/mitigations, 39 traces — searchable, click-through detail views), and an embedded **swarm showcase + scaling runner** (tiles + heatmaps + lab probes). |
| A2A Paper Trading | End-to-end A2A financial validation with the local Qwen4-35B-A3B brain. Tweak guardrails (notional/qty/order caps, symbol + egress allowlists, PII/secret/injection/schema filters, risk approval; `paper_trading_only` locked), run a single validation or the 5-arm guardrail sensitivity sweep, inspect case effectiveness and model thinking traces, download JSON / report.md / observation notes. |
| Consumption | Token/cost consumption from two sources: Fox-Dash telemetry (`../FoxServicesSparkDash` ledger — per-spark/model prompt/cached/generated tokens, bucketed chart, recent gateway requests, source health, LiteLLM catalog cost estimates) and this dashboard's own recorded A2A runs (exact server-reported tokens per run, persisted as JSONL next to the agent store). Range 24h/7d/14d/30d/all; Fox-Dash offline degrades gracefully. |
| Experiment Ledger | Append-only provenance for every eval this server executes (simulate, sensitivity, playbook, campaign, swarm/monitor, plan, adjudication, chat, A2A). Each entry snapshots the agent spec (+hash), scenario(s), seed, effective params, catalog live/fallback + counts, engine/backend/model, input/result hashes, and outcome summary, linked parent→children (sensitivity→simulate, phase→plan, judge→phase, sweep arms→sweep, monitor completion→start). Every result surface stamps `experiment_run_id`/`ledger_seq`/`result_hash` with a traceback shortcut; deterministic kinds can be **re-run from the ledger** and hash-verified. Playbook "Show results" now replays the last recorded playbook experiment from the ledger instead of rendering a localStorage cache. Persisted to `experiments.jsonl` next to the agent store (`EXPERIMENT_LEDGER` overrides). |
| Monitor | Live tick stream (SSE) with compromised-vs-detected chart, warmup shading, detection markers, MTTD line, event log, done summary (verdict, score, MTTD, peak, SLA). Leads with the SWARM-GUARD workflow panel (batch → ledger verification, metric glossary shortcut). |
| Swarm Lab | Guardrail-Lab-style experiment design (sibling `AI-Agents-Patterns` parity): free-text idea → deterministic keyword analysis (risk 0–100, signals, suggested topology/archetype/detectors/controls applied to the config), or seed the config from a catalog pattern/scenario heuristic; live topology diagram plus a **real swarm graph** (adjacency, seed-rogue slots and guarded slots now returned by `/api/swarm/fleet`; nodes positioned by topology — serpentine chain, supervisor hub, BFS layers, circle mesh — red seeds pulsing, amber one-step neighbors receiving rogue messages, green guarded rings); **coverage sweep** via `/api/swarm/fleet` (step 10/25/50pp × reps, paired seeds) with detection/early curves, results table (MTTD/peak/precision), cov90 verdict and one-click ledger-batch verification; save/load/export lab collection in localStorage. |
| Campaign | Bounded combinatorial run (sample/seed/strategy) → summary, worst cells, per-dimension table, donut + bar charts. Cap: 2000 cells / 100M cell-ticks per request. |
| Playbook | One-click end-to-end assessment: one agent × every scenario (× cascade classes) on the target setup, with verdict table, worst-cells chart, pass/fail donut, and JSON download. Domain/cascade filters + thresholds supported. **Show results** re-renders the last stored assessment (survives reload via localStorage); **Force re-run** bumps the seed for a fresh draw. |
| Planner | Fox agentic planner (Qwen): drafts a phased plan of action covering every scenario for the agent, ordered by risk; per-phase “Run this phase” executes a scoped playbook run and “Judge with axiom” gets an independent model verdict on the executed cells. Large sets are split into severity waves (single long prompts exceed the router's reliable window); per-wave deterministic fallback if a backend is down. |
| Research | **Research intelligence cycle**: grounded library (A2ABreak + 12 works, filterable) with section-level facts, Mermaid core-concept diagrams, and per-work coverage metadata (topics × implemented/partial/not-modeled × linked attack cases). Sub-views: **Library** (docs + diagrams, theme-aware), **Coverage matrix** (literature × suite table, detector-quality chart/table, gap list with open-in-library links), **Live radar** (arXiv scan across multi-agent/LLM-agent security queries, de-duplicated against the library, NEW badges), **Plan of Action** (deterministic synthesis of gaps + detector metrics + ledger failures + radar intake + deferred roadmap into phased, evidence-cited actions; recorded in the ledger so the next plan measures what changed). All library content is embedded at build time (offline-safe); diagrams follow the active UI theme and re-render on theme change, with failed diagrams keeping flagged source visible. |
| Design | Design & Architecture docs with live Mermaid diagrams (sibling-style tab): system context, runtime flows, data model, threat model, matrix & reporting. Source toggle per doc. |
| Model | Backend health (axiom / fox-services), failover chat with backend pin. |

## Runtime extensions (private sibling repos)

The dashboard can load **private sibling repos as extensions** without
their code ever entering this repo: a sibling directory containing
`extension.json` (`{id, name, description, entry}`) is discovered at
request time (`GET /api/extensions`, dirs from
`DASHBOARD_EXTENSIONS_DIR` (colon-separated extension roots or
containers of extensions; defaults include `../crypto-test-bench`,
`/extensions/crypto-test-bench`, and this repo’s `extensions/`
sample collection, mounted at `/extensions/samples` in Docker),
served under `/extensions/{id}/…` with
canonical-path traversal protection, and shown in the top-level
Test Bench tab (discovery-gated) hosting it in an iframe. Absent
sibling ⇒ tab hidden. The Crypto
Test Bench (fictionalized trade-agent design/evaluations/reporting)
lives in `../crypto-test-bench` (local-only, no remote) and loads
this way; its registry remains the single source for the mapping
test in this repo. The Test Bench tab’s extension selector lists
every discovered extension: the private crypto bench plus the
13 sample benches under `extensions/` (crypto/finance ×
hierarchical+council, e-commerce sequential, drug-discovery
human-gated+hierarchical, coding supervisor, research council,
healthcare/legal × hierarchical+council) — each mirroring the private
bench's sections (Design architecture with a Swarm-Lab-themed topology
Mermaid diagram — parent posts its resolved Fox-Dash palette to the
iframe and diagram clicks open the dashboard's full-window overlay via
a same-origin frame click hook — plus per-component architecture
detail cards (mandate, inputs/outputs, controls, compromise
blast-radius, jump-to-test) with a Highlight-by-plane toggle/pills
that glow matching cards, test rows and topology nodes and dim the
rest, Simulation vs live mode with a mode-flow
diagram, Evaluation mapping, an executable 5-case Test catalogue (click a row
for its flow diagram + explanation detail panel), and an
Evaluation report with live fleet runs, trajectory chart and rogue table).
See `docs/QUAI-RADAR-TRADE-EVAL.md` for the mapping the private
bench presents.

## Playbook Studio

The Playbook pane hosts the Studio (Phase A): a filterable **Attack
Library** (OWASP ASI + MITRE ATLAS, served by `GET /api/playbooks`
from the embedded `examples/scenario-packs/playbook-library.json`,
grouped by surface), a **Composer** (stage editor with
add/reorder/remove, tick-range derivation, the six seeded mutation
operators from `crates/sim` ported to JS for on-the-fly variants,
topology selection, save-as-scenario-pack), and execution through the
existing playbook runner with **spectrum level + execution mode**
ledger tagging. Results show four-way counts in the heading and the
shared Four-Way/Privacy panels feed from simulate/campaign/fleet
runs. **Promote failing cases** downloads a regression scenario pack
(cap 50) importable via `--scenarios-dir`. Composed fleet preview
runs the selected topology through `/api/swarm/fleet` (stages are
saved in the pack; payload-level live replay goes through cassettes /
`import-trace`).

## API

| Endpoint | Method | Notes |
|---|---|---|
| `/api/health` | GET | liveness + catalog counts |
| `/api/catalog` | GET | live sibling catalog or pinned fallback |
| `/api/dims` | GET | dimension names + cartesian sizes |
| `/api/agents` | GET/POST | list / load-or-update (validated) |
| `/api/agents/presets/reset` | POST | restore the 4 presets |
| `/api/agents/{id}` | DELETE | remove |
| `/api/simulate` | POST | `{agent_id\|spec, scenario_id?, cascade, severity, seed, swarm, ticks, inject}` → guardrail + cascade + swarm + trajectory + rogue detail + merged verdict |
| `/api/sensitivity` | POST | leave-one-out sweep: drop each control/detector once → deltas, flips, load-bearing control |
| `/api/scenarios` | GET | full scenario records (attack chain, protections, detection, trace id) |
| `/api/run` | POST | `{sample≤2000, seed, strategy, swarm, ticks, inject}` |
| `/api/swarm` | POST | single swarm + full trajectory |
| `/api/swarm/fleet` | POST | `{agent_id\|spec, swarm?, ticks?, inject?, seed?, coverage?, thresholds?, batch_id?, label?}` → heterogeneous-fleet run for guardrail-scaling sweeps: seeded fraction of slots guarded (rest unguarded), full outcome incl. detection_by_archetype, FP/precision, trajectory. Ledger kind `swarm_fleet`. Powers SWARM-GUARD-2 (`examples/swarm-guard-experiment/REPORT-2.md`) |
| `/api/swarm/showcase` | POST | `{seed?, replicates?, swarm?, ticks?, scaling?, scaling_replicates?}` → randomized rogue trials over 4 production scenarios (corporate-card, trading desk, medical/clinical, e-commerce helpdesk): per-replicate trajectories with randomized detector thresholds/archetype pools, aggregates (detection %, early ≤10/≤20, MTTD median/p95, peak), per-archetype breakdown, optional **guardrail-scaling grid** (fleet size 10/30/60/120 × guarded coverage 0–100% with heterogeneous per-agent guardrail profiles; heatmap + diminishing-returns analysis in report), per-scenario Mermaid diagrams, early-detection explanations, a **How to read the detection charts** guide (trajectory axes/cursor/gap semantics + scaling-heatmap reading; in UI, `report_md`, generated reports and the `report.md` appendix), and a complete `report_md` including a **Lab orchestration & evidence** section (live HTTP probes of DGX-01/GPU-Node/DGX-00 with status+latency, orchestration Mermaid diagram, ledger detection-evidence table), and `lab` + `ledger_evidence` in the JSON. `generate_artifacts.py` **appends** a fresh lab-evidence appendix to `report.md` (marker-delimited, previous report preserved verbatim) instead of overwriting it. Ledger: `swarm_showcase` parent + `swarm_scenario` children. Pre-rendered GIF/WebM artifacts + report in `examples/swarm-showcase/`, plus a detailed **experiment report** (`EXPERIMENT-REPORT.md`: pre-registered hypotheses H1–H5, full method, computed verdicts, lab probes, ledger evidence, reproduction) regenerated by `generate_artifacts.py` |
| `/api/a2a/info` | GET | default guardrails, local brain config (API key redacted), agent cards, attack cases, sweep profile names |
| `/api/a2a/trade` | POST | `{seed?, guardrails?, brain?}` → end-to-end A2A paper-trading run (paper-only enforced); partial overrides merged onto env defaults |
| `/api/a2a/sweep` | POST | `{seed?, brain?}` → 5-arm natural experiment (guardrail sensitivity + causal notes) |
| `/api/compare` | POST | `{agent_ids\|specs, seeds[], scenario…, swarm/ticks/inject}` → paired comparison with common random numbers: per-agent stats (mean±95% CI, Wilson pass-rate CI) + paired Δ vs first agent with CIs; records a `compare` parent + per-run `simulate` children in the ledger |
| `/api/simulate` (replicates) | POST | optional `replicates: 1..=16` → seeds seed..seed+n-1 with `replicate_stats` (mean/sd/median/CI95/Wilson) and per-seed ledger children |
| `/api/experiments` | GET | `?kind=&agent_id=&label=&limit=` → `{total_recorded, experiments:[…]}` newest first (full records incl. agent spec snapshot + stored replay request) |
| `/api/experiments/{run_id}` | GET | traceback `{record, ancestors:[…root-first], children:[…]}`; 404 unknown id. Eval POSTs accept optional `parent_run_id`/`batch_id`/`label` and stamp `experiment_run_id`/`ledger_seq`/`result_hash` onto responses |
| `/api/experiments/{run_id}/bundle` | GET | publication export `{record, ancestors, children, replay hint}` |
| `/api/research/coverage` | GET | coverage matrix: per-work topics/status/case_ids, per-topic coverage %, detector metrics, attack-case inventory, cycle state (last plan + experiments since) |
| `/api/research/radar` | GET | `?hours=&max=` live arXiv scan (3 topic queries, de-duplicated vs library, per-query status, per-paper `ground_preview` grounding counts; `ARXIV_API_BASE` overrides) — degrades per-query when offline |
| `/api/research/plan` | POST | `{focus?, radar_hours?, parent_run_id?}` → deterministic Plan of Action (phases/actions/evidence/verify), recorded as kind `research_plan` |
| `/api/research/{id}/summarize` | POST | LLM grounding pipeline for one radar-intake work: Qwen4-35B structured summary + validated Mermaid concept diagram from its abstract, persisted + ledger-recorded (`research_summarize`) |
| `/api/research/ingest` | POST | `{arxiv_ids[1..=50], parent_run_id?}` → bulk-ingest radar papers into the library (server-side arXiv fetch by id_list, de-duplicated vs embedded + ingested, persisted to `research-ingested.jsonl` **auto-grounded at intake**: `ground_paper()` scores title+abstract against the live catalog (patterns/scenarios/cascades, ≥3 distinctive tokens), the A2A attack-case taxonomy (≥2), and detector relevance, storing ground facts with sources + linked ids and upgrading coverage status to `partial` when grounding is strong; radar responses carry a `ground_preview` per paper and the UI shows the grounding counts before intake); recorded as kind `research_ingest`. Radar UI has per-card checkboxes + select-all/clear + count-gated Ingest button |
| `/api/patterns` | GET | `?cat=&domain=&q=` sibling-catalog patterns (107 live; summary projection + category counts), `GET /api/patterns/{id}` full record incl. Mermaid diagram + failures |
| `/api/cascades` | GET | `?cls=&domain=` cascade summaries (180 live), `GET /api/cascades/{id}` full (path, amplifiers, mitigations, refs) |
| `/api/traces` | GET | trace summaries + metrics (39 live); `GET /api/traces/{id}` full incl. flow diagram |
| `/api/scenarios/custom` | POST | Scenario Studio: `{pattern_id?, failure_index?, cascade_record_id?, title?, domain?, severity?, cascade?, description?, attack_chain?, protections?}` → creates a user scenario (persisted `user-scenarios.jsonl`, ledger `scenario_create`) resolvable in Simulate/Playbook/Planner; `DELETE /api/scenarios/custom/{id}` removes it |
| `/api/consumption` | GET | `?range=24h\|7d\|14d\|30d\|all&group=type\|model\|spark` → `{foxdash:{online,error,totals,series,models,chart,history,requests,sources,prices}, local:{runs,totals,by_model}}`. Fox-Dash proxied from `FOXDASH_URL` (default `http://127.0.0.1:5555`); A2A summaries now carry exact `prompt_tokens`/`completion_tokens`/`cached_tokens`/`total_tokens` + `thinking_calls` |
| `GET /api/monitor/stream?agent_id=…` | GET (SSE) | `agent` → `tick`* → `done`; optional `bt/gt/ct` threshold overrides (0.1..=10) |
| `/api/swarm`, `/api/simulate`, `/api/sensitivity` | POST | optional `thresholds: {behaviour, goal, collusion}` (defaults = sibling `RG_DETECTORS` tuning; lower = more sensitive) |
| `/api/plan` | POST | `{agent_id\|spec, goal?, domains?, model?, backend?}` → Fox-authored phased plan over every scenario (validated exact-once coverage, auto-repair disclosed) or deterministic fallback; per-phase `suggested` swarm config |
| `/api/adjudicate` | POST | `{agent_id\|spec, goal?, cells:[{scenario_id,…verdict,score,broken}]}` → independent model agree/disagree per executed cell + overall read (fallback text when backends down) |
| `/api/playbook` | POST | `{agent_id\|spec, scenario_ids?, cascades?, domains?, seed, swarm, ticks, inject, thresholds?}` → one agent × every scenario: per-cell verdicts, summary, worst-10, full rows |
| `/api/llm/health` | GET | per-backend probe (axiom first) |
| `/api/llm/chat` | POST | `{messages≤20, model?, backend?}` + `X-Fox-Backend` pin; failover, deterministic local fallback |
| `/api/design` / `/api/design/{id}` | GET | 5 architecture docs (grouped) + markdown |
| `/api/research` | GET | grounded research library: metadata, group, summary, ground-fact count |
| `/api/research/{id}` | GET | one work: metadata + `ground:[{claim,source}]` + markdown with Mermaid blocks; 404 on unknown id |
| `/vendor/mermaid.min.js` | GET | Sibling-vendored Mermaid when the checkout is present (404 → code blocks) |

## Operator auth

Set `OPERATOR_TOKEN` to gate the mutating endpoints (`POST /api/agents`,
`POST /api/agents/presets/reset`, `DELETE /api/agents/{id}`). Same-origin
browser traffic (Origin/Referer authority == Host) stays exempt — the
dashboard UI keeps working tokenless; scripts and `curl` must send
`x-operator-token`. Unset = open (dev default).

## Backend failover

Order comes from `LLM_PRIMARY` (`axiom` default — the tailnet GPU node when
reachable; `fox` flips it). Empty URLs drop out. Probes are fast-fail on the
secondary (2.5 s) so the status pill settles quickly. Both down ⇒ chat
returns `fallback: true` with a deterministic guardrail checklist, and every
simulation endpoint keeps working (all sim math is local and seeded).

Every backend call carries `x-service-name` (`FOX_SERVICE_NAME`, default
`agent-eval-dashboard`) so Fox-Services attributes the traffic to this app
instead of `gateway-unknown`.

## Defaults & limits

| Endpoint / flag | Defaults | Caps |
|---|---|---|
| `POST /api/simulate` | swarm 60 · ticks 80 · inject 2 · seed 7 | swarm 1..1000 · ticks 1..500 · inject ≤ swarm |
| `POST /api/swarm` | swarm 120 · ticks 80 · inject 2 · seed 7 | same as simulate |
| `POST /api/sensitivity` | swarm 60 · ticks 80 · inject 2 · seed 7 | same as simulate |
| `GET /api/monitor/stream` | swarm 120 · ticks 80 · inject 2 · seed 7 · pace 80ms | same sim caps · pace 5..1000ms |
| `POST /api/run` | sample 200 · seed 42 · swarm 60 · ticks 80 · inject 2 | sample 1..2000 + sim caps; exhaustive refuses over-cap products |
| CLI `run` | same as `/api/run` | sample must be ≥ 1 |
| Experiment ids | `exp-<12 hex of FNV-1a cell content>` | content-stable: same cell, same id across runs and sample sizes |

`LLM_READ_TIMEOUT` is the total per-backend budget (connect + read); the
primary health probe is capped at 6 s, secondaries at 2.5 s.

## LAN & Tailscale (Docker Compose)

`docker compose up -d --build` publishes the dashboard on `0.0.0.0:${APP_PORT:-5176}`
via `network_mode: host` (Linux), so it is reachable from the LAN and over
Tailscale:

- LAN: `http://<host-lan-ip>:5176`
- Tailscale: `http://<host-tailscale-ip>:5176` or `http://<host>.<tailnet>.ts.net:5176`

Host networking is deliberate: the local Qwen4-35B-A3B llama-server listens on
`127.0.0.1:18434` only, so the container shares host loopback to use it as the
A2A agent brain. The API key file is bind-mounted read-only and never written
into reports (`BrainConfig.api_key` is skipped on serialization).

Set `OPERATOR_TOKEN` in `.env` (git-ignored) before exposing on LAN/Tailscale:
browser UI traffic from the same origin stays exempt, while scripts hitting
`/api/agents` mutations or `/api/a2a/trade` / `/api/a2a/sweep` must send
`x-operator-token: <token>`.
