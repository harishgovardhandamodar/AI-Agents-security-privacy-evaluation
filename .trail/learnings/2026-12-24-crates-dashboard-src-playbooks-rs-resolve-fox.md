---
title: "crates/dashboard/src/playbooks.rs resolve_agent (inline spec Value -> AgentSpec via resolve_spec)"
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-345e6502
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/playbooks.rs
  - crates/dashboard/tests/integration.rs
---

## Decided
- Added the sketch's missing resolve_agent to crates/dashboard/src/playbooks.rs: async fn resolve_agent(state, agent_id, spec: Option<serde_json::Value>) decodes the inline spec into AgentSpec (400 on malformed JSON), then delegates to routes::resolve_spec for validation/registry lookup (404 unknown id, 400 neither). RunPlaybookRequest.agent_spec changed from typed AgentSpec to Value to match the sketch; ledger request still stores the resolved spec snapshot.
- Covered by integration test playbooks_run_resolve_agent_variants: inline partial spec resolves (200), missing both -> 400, unknown id -> 404, malformed spec -> 400.

## Watch out
- resolve_spec (routes.rs) remains the sync typed path used by fleet/simulate/playbook handlers; resolve_agent is the playbooks Value-decoding front door over it — keep error mapping in resolve_spec as the single source.
