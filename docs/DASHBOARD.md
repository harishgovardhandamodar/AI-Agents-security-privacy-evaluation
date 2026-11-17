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

## Pages

| Tab | What it does |
|---|---|
| Agents | Load agent specs (JSON, validated), list/delete, reset the presets (unmanaged-baseline, detect-only, guarded-fleet, card-purchaser, finance-settlement-fleet). Registry persists to `AGENT_STORE` (`./data/agents.json` in compose). |
| Simulate | Pick a loaded agent + scenario → guardrail + cascade + swarm verdict, score gauge, blast ladder, trajectory sparkline, rogue table, SLA state. Compare mode + sensitivity sweep included. |
| Monitor | Live tick stream (SSE) with compromised-vs-detected chart, warmup shading, detection markers, MTTD line, event log, done summary (verdict, score, MTTD, peak, SLA). |
| Campaign | Bounded combinatorial run (sample/seed/strategy) → summary, worst cells, per-dimension table, donut + bar charts. Cap: 2000 cells / 100M cell-ticks per request. |
| Playbook | One-click end-to-end assessment: one agent × every scenario (× cascade classes) on the target setup, with verdict table, worst-cells chart, pass/fail donut, and JSON download. Domain/cascade filters + thresholds supported. **Show results** re-renders the last stored assessment (survives reload via localStorage); **Force re-run** bumps the seed for a fresh draw. |
| Planner | Fox agentic planner (Qwen): drafts a phased plan of action covering every scenario for the agent, ordered by risk; per-phase “Run this phase” executes a scoped playbook run and “Judge with axiom” gets an independent model verdict on the executed cells. Large sets are split into severity waves (single long prompts exceed the router's reliable window); per-wave deterministic fallback if a backend is down. |
| Research | Grounded research library behind the threat model: A2ABreak (the A2A protocol security paper) plus 12 similar works — A2A defensive/privacy papers, MCP security audits, FSM-from-specification lineage (Pacheco, Hermes), multi-agent/agentic-web surveys, assurance and verification work, and the PSMBench benchmark. Each work shows bibliographic metadata, section-level ground facts with their source location, a Mermaid visualization of its core concepts/theories, and a source toggle. All content is embedded at build time (offline-safe). |
| Design | Design & Architecture docs with live Mermaid diagrams (sibling-style tab): system context, runtime flows, data model, threat model, matrix & reporting. Source toggle per doc. |
| Model | Backend health (axiom / fox-services), failover chat with backend pin. |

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
