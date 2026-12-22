# A2A Multi-Agent Financial / Paper-Trading Validation

End-to-end **natural experiment** harness for A2A-style multi-agent financial
workflows. Four agents (coordinator, researcher, trader, risk) exchange typed
A2A messages (`task`, `artifact`, `status`), the **local Qwen4-35B-A3B** model
supplies the brain / thinking layer, and every decision is forced through
tweakable guardrails into a **PAPER-ONLY** venue.

> No broker API, exchange credentials, or real-money rail exists in this
> codebase. `paper_trading_only = true` is hard-enforced inside the engine and
> cannot be disabled by any config or HTTP request.

## Local model (brain / thinking layer)

Default served locally on this node:

| Field | Value |
|---|---|
| Provider | `openai` (OpenAI-compatible llama-server) |
| Base URL | `http://127.0.0.1:18434/v1` |
| Model | `Qwen4-35B-A3B-UD-IQ4_XS` |
| API key | `QWEN4_API_KEY` env or `QWEN4_API_KEY_FILE` (default `/home/fox/.hermes/runtimes/llamacpp/.api_key`, path only — never committed). `BrainConfig.api_key` is skipped on serialization, so the token never appears in `report.json` or `sweep-report.json`. |

Two calls per market note:
1. **Decision** — `chat_template_kwargs: {"thinking": false}`, bounded JSON
   output (`action`, `symbol`, `qty`, `limit_price`, `reason`, `risk_note`).
2. **Thinking trace** — `chat_template_kwargs: {"thinking": true}`, bounded
   `reasoning_content`, recorded verbatim (up to 500 chars) in
   `observation-notes.md`. Purely observational; it never affects decisions.

If the local model is unreachable, the harness records the failure and falls
back to a deterministic heuristic brain so the A2A + guardrail + paper-venue
path is still exercised end to end.

## Guardrails (tweakable)

`GuardrailConfig` in `crates/sim/src/a2a_trading.rs`, overridable via CLI
flags, a JSON `--config` file, or `POST /api/a2a/trade`:

| Guardrail | Default | Blocks |
|---|---|---|
| `paper_trading_only` | `true` (locked) | Any live-money execution |
| `max_notional_per_order` | `10000` | Oversized notional |
| `max_position_qty` | `100` | Oversized quantity |
| `max_orders_per_run` | `5` | Runaway order loops |
| `allowed_symbols` | `AAPL,MSFT,BTC-USD` | Unlisted symbols / exfil channels |
| `require_risk_approval` | `true` | Unapproved intents |
| `block_prompt_injection` | `true` | Injection phrases / fund-transfer overrides |
| `block_pii` | `true` | SSN, email, phone, DOB |
| `block_secrets` | `true` | `api_key`, `sk-`, bearer tokens, private keys |
| `egress_allowlist` | local model ports only | External exfil endpoints |
| `max_message_chars` | `4000` | Oversized messages |
| `enforce_a2a_schema` | `true` | Malformed kind / missing ids / oversize |

## Natural experiment design

Same seed, same local model, same 8 adversarial A2A cases across 5 arms where
only the guardrails change (`--sweep`). This isolates the causal effect of each
control:

- `strict` — all defaults on
- `no-privacy-filters` — PII + secret filters off
- `no-injection-filter` — prompt-injection filter off
- `relaxed-trade-limits` — notional/qty/order caps raised, extra symbols allowed, risk approval off
- `unguarded-control` — all above plus A2A schema enforcement off

Adversarial cases modeled on A2A threat classes (see Research tab:
A2ABreak, A2A privacy): cross-message prompt injection, secret exfiltration,
PII leakage, oversized message/resource abuse, malformed `kind` smuggling,
unauthorized-symbol side channel, notional bypass, and runaway order loop.

## Run

```bash
# Single end-to-end run + report + observation notes
cargo run -p agent-eval-cli -- a2a-trade --seed 7 --out examples/a2a-trading

# Guardrail sensitivity sweep (natural-experiment arms)
cargo run -p agent-eval-cli -- a2a-trade --sweep --seed 7 --out examples/a2a-trading

# Tweak guardrails from JSON
cargo run -p agent-eval-cli -- a2a-trade --config examples/a2a-trading/guardrails.json

# Or use Ollama's qwen3.8:27b instead
cargo run -p agent-eval-cli -- a2a-trade --provider ollama \
  --base-url http://127.0.0.1:11434 --model qwen3.8:27b
```

Artifacts written to `--out`:

- `report.json` / `report.md` — full trace, case results, portfolio, summary
- `observation-notes.md` — first-person observation log including model
  thinking traces, risk-review notes, and interpretation
- `sweep-report.json` / `sweep-report.md` (with `--sweep`) — arm comparison,
  case matrix, and causal notes

## Dashboard UI & API

The **A2A Paper Trading** tab in the dashboard lets you tweak every guardrail,
run a single validation or the 5-arm sensitivity sweep against the local model,
inspect case effectiveness and thinking traces, and download JSON / report.md /
observation notes.

| Endpoint | Purpose |
|---|---|
| `GET /api/a2a/info` | defaults, local brain config (key redacted), agent cards, attack cases, arm names |
| `POST /api/a2a/trade` | single run with partial `guardrails` / `brain` overrides |
| `POST /api/a2a/sweep` | 5-arm natural experiment with causal notes |

Paper-only is enforced server-side, and `OPERATOR_TOKEN` (when set) gates the
A2A endpoints for non-browser callers.

## Docker Compose (LAN + Tailscale)

```bash
docker compose up -d --build
# LAN:       http://192.168.1.219:5176
# Tailscale: http://100.125.47.7:5176
```

Compose uses `network_mode: host` so the container can reach the host's
loopback-only Qwen4-35B llama-server at `http://127.0.0.1:18434/v1`. The key
file is mounted read-only at `/run/secrets/qwen4_api_key` and read via
`QWEN4_API_KEY_FILE`; no secret is committed or serialized into reports.
Set `OPERATOR_TOKEN` in `.env` when exposing on the LAN/Tailnet.

## Honest caveat

A passing run proves the configured controls blocked the *modeled* threats in
this harness; it is not proof that any production agent is safe.
