---
title: "A2A paper-trading harness uses local Qwen4-35B behind guardrails, not as the security boundary"
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-382822d1
scope: repo
status: active
src: agent
touches:
  - Cargo.lock
  - README.md
  - crates/cli/src/main.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/tests/integration.rs
  - crates/sim/Cargo.toml
  - crates/sim/src/lib.rs
---

## Decided
- End-to-end A2A financial validation lives in `crates/sim/src/a2a_trading.rs`, exposed via `agent-eval a2a-trade` and `POST /api/a2a/trade`.
- Agent brain defaults to locally served `Qwen4-35B-A3B-UD-IQ4_XS` on the OpenAI-compatible llama-server at `http://127.0.0.1:18434/v1`; the API key is read from `QWEN4_API_KEY` or `QWEN4_API_KEY_FILE` (default path `/home/fox/.hermes/runtimes/llamacpp/.api_key`), never committed. `BrainProvider::Ollama` remains available as an alternative.
- Guardrails, not the model, are the security boundary: every A2A message and every proposed trade intent is validated independently of model text; `paper_trading_only` is forced to `true` inside the engine even if a config or HTTP caller sends `false`.
- Natural experiment uses 5 guardrail arms with a shared seed, plus observation notes that capture the model's `reasoning_content` thinking trace separately from the JSON decision.

## Tried and ruled out
- Ollama `qwen3.8:27b` with `think: true` truncated the bounded JSON reply; `think: false` fixed JSON but lost the thinking trace. Switching to llama-server's Qwen4-35B with `chat_template_kwargs.thinking=false` for decisions and a separate bounded `thinking=true` call for observation notes gives both clean JSON and genuine reasoning traces.

## Watch out
- `BrainConfig.api_key` must stay `#[serde(skip_serializing)]`: without it the local runtime token was written verbatim into `report.json` / `sweep-report.json`. Keep reports redacted (test `brain_api_key_is_never_serialized_into_reports` guards this).
- `reqwest::blocking` in the shared sim harness requires `spawn_blocking` when called from the async dashboard route.
- Existing dashboard integration tests assume the live sibling `../AI-Agents-Patterns/data` catalog; 4 of them fail when only the air-gapped fallback catalog is present (pre-existing, unrelated to A2A work).
