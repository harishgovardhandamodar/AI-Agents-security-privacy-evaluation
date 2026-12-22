---
title: Compose LAN/Tailscale brain wiring and serialized-secret merge trap
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-674128b9
scope: repo
status: active
src: agent
touches:
  - ".env.example"
  - Cargo.lock
  - README.md
  - crates/cli/src/main.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
  - crates/sim/Cargo.toml
---

## Decided
- `docker-compose.yml` uses `network_mode: host` so the container shares the host loopback and reaches Fox's local Qwen4-35B llama-server at `http://127.0.0.1:18434/v1`; that makes port `${APP_PORT:-5176}` reachable on both LAN and Tailscale without publishing a separate port or needing `host.docker.internal`.
- `QWEN4_API_KEY_FILE` is bind-mounted read-only at `/run/secrets/qwen4_api_key` and read by `brain_from_env()`; `A2A_BRAIN_*` env vars drive the CLI and dashboard defaults.
- The dashboard's A2A Paper Trading UI tab uses `/api/a2a/info`, `/api/a2a/trade`, `/api/a2a/sweep`; `OPERATOR_TOKEN` gates the A2A endpoints for non-browser callers while `sec-fetch-site: same-origin` browser calls stay exempt.

## Watch out
- `BrainConfig.api_key` is `#[serde(skip_serializing)]` to keep the local runtime token out of reports. Merging `serde_json::to_value(brain_from_env())` with an HTTP override therefore silently drops the key and makes `model_available()` fall back to heuristics (`model_calls=0`). `resolve_brain()` restores `base.api_key` after deserialization and never lets HTTP callers override it; unit test `brain_override_keeps_runtime_api_key` guards this.
- `require_operator()` must return `Ok(())` immediately on `sec-fetch-site: same-origin`; treating it as merely "not rejected" still demands `x-operator-token` on same-origin GETs without a Referer, breaking the UI when `OPERATOR_TOKEN` is set.
