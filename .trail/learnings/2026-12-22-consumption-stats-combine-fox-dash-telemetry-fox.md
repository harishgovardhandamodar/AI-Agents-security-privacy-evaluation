---
title: Consumption stats combine Fox-Dash telemetry with exact local token counters
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-5ae4c748
scope: repo
status: active
src: agent
touches:
  - ".env.example"
  - crates/dashboard/src/lib.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
  - crates/sim/src/a2a_trading.rs
  - crates/sim/src/lib.rs
  - docker-compose.yml
---

## Decided
- The Consumption tab has two sources: Fox-Dash telemetry proxied server-side from `FOXDASH_URL` (default `http://127.0.0.1:5555`, host networking makes loopback work in Compose) via `GET /api/consumption`, and this dashboard's own A2A runs recorded into a JSONL ledger (`CONSUMPTION_STORE`, default next to the agent store) and reloaded on startup.
- Token counts are the server-reported `usage` counters from llama-server / Ollama (`prompt_tokens`, `completion_tokens`, `prompt_tokens_details.cached_tokens`), summed over decision + thinking calls — never the configured `max_tokens` budget, which overstates small replies.
- The GUI theme is a port of Fox-Dash's tokens (`../FoxServicesSparkDash/src/index.css` + `src/styles/shell.css`): dark/light/white/oled custom properties, amber accent, 248px rail shell, preference stored under the shared `foxdash-theme` localStorage key and applied pre-paint.

## Watch out
- Fox-Dash offline must degrade (`foxdash.online=false`), not fail: its ledger currently reports zero-token spark series even when its sources (fox-services gateways, OpenCode CSV, LiteLLM catalog) are configured — render sources/prices anyway so "zero" is distinguishable from "down".
- The `./data` bind mount is root-owned when Docker creates it, and the container runs as uid 1000: `agents.json` and `consumption.jsonl` writes then fail. Ledger appends now log to stderr on failure; keep `./data` owned by uid 1000 (see docker-compose.yml header).
- Fox-Dash's `/api/model-prices` catalog is ~4840 models: only proxy the subset for models present in the totals, or the browser payload balloons.
