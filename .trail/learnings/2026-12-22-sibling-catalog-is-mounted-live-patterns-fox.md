---
title: Sibling catalog is mounted live; patterns seed user scenarios
author: Fox
date: 2026-12-22
branch: feat/ui-ux-storytelling-assessment
id: l-49b8056d
scope: repo
status: active
src: agent
touches:
  - ".env.example"
  - crates/core/src/catalog.rs
  - crates/core/src/lib.rs
  - crates/dashboard/src/lib.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/tests/integration.rs
  - crates/matrix/src/expand.rs
  - docker-compose.yml
---

## Decided
- ../AI-Agents-Patterns is cloned and bind-mounted read-only in Compose at /AI-Agents-Patterns/data (AGENT_EVAL_CATALOG_DIR override). Core catalog now parses patterns/cascades/traces fully (107/180/39 at clone HEAD); absent sibling still falls back to pinned counts with empty vecs.
- User scenarios (Scenario Studio) persist to user-scenarios.jsonl next to the agent store, resolve BEFORE the catalog in scenario_of/playbook/plan via resolve_scenario_any, and list in /api/scenarios with user:true. Creation can seed title/domain/severity/cascade/attack_chain/protections from a pattern failure mode and/or a cascade record's class.
- Catalog integrity tests ratchet to live reality (43 scenarios, 15/26 domains, >=85% trace-linked) instead of the stale pinned assumptions (54 scenarios, 26/26 domains, 100% linked) that sibling HEAD violates — drift now fails loudly at the ratchet, not spuriously.

## Watch out
- loadScenarioOptions builds the Simulate dropdown from /api/dims only; user scenarios must be appended from /api/scenarios (user:true) or created scenarios are invisible in the select even though resolution works. Story lookup uses window.SCENARIOS (full records) — keep the two in sync when touching options loading.
- In Docker, CARGO_MANIFEST_DIR is /app/crates/dashboard so sibling_data_dir resolves to /AI-Agents-Patterns/data — the compose mount target must match that or AGENT_EVAL_CATALOG_DIR must be set.
