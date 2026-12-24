---
title: crates/sim/src/cassette.rs VCR + mutate.rs fuzzing; cli probe connectors; report OTLP
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-fb60ccfb
scope: repo
status: active
src: agent
touches:
  - Cargo.lock
  - crates/cli/Cargo.toml
  - crates/cli/src/main.rs
  - crates/dashboard/src/routes.rs
  - crates/report/src/lib.rs
  - crates/report/src/render.rs
  - crates/sim/src/a2a_trading.rs
  - crates/sim/src/lib.rs
  - docs/GOLD_STANDARD_ROADMAP.md
---

## Decided
- Remaining roadmap built on feat/gold-standard-foundation: content-addressed VCR cassettes (canonical-JSON hash filenames, record-if-absent) in crates/sim/src/cassette.rs, wired into BrainProvider::Cassette + record_cassettes (sim brain, decision + thinking paths) and the dashboard llm_chat proxy (AGENT_EVAL_CASSETTE_RECORD=1 records, AGENT_EVAL_CASSETTE_REPLAY=1 serves offline with loud 502 on miss).
- Hybrid fuzzing: crates/sim/src/mutate.rs six seeded operators (seed+index hashed streams), fuzz_attack_cases for the A2A catalogue, `agent-eval mutate` JSON out.
- Connectors: crates/cli/src/probe.rs — probe --url (A2A agent card, MCP HTTP incl. SSE) and --mcp-stdio (spawned newline JSON-RPC), cassette-recordable steps; reqwest blocking added to cli deps.
- OTel: render_otlp in crates/report (root span per experiment + tick children, deterministic ids from seed); traces.otlp.json emitted always (swarm cmd retains trajectories via run_swarm_full).
- Release/PyPI scaffolded only: .github/workflows/release.yml (tag-triggered native builds + checksums) and pure-Python subprocess wrapper in python/ (tested locally vs built binary); actual publish needs CI/PyPI credentials unavailable here — do not claim released.

## Watch out
- Cassette hash is FNV-1a-based (not cryptographic): fine for local test fixtures, not a security boundary.
- Dashboard summarize/adjudicate brain matches treat Cassette as OpenAI endpoints (no replay there); llm_chat is the cassette-replay surface.
