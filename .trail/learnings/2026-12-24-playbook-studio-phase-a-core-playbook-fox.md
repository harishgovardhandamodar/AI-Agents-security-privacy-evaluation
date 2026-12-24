---
title: "Playbook Studio Phase A: core playbook types + /api/playbooks + studio UI; Dockerfile examples embed"
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-8ab4be67
scope: repo
status: active
src: agent
touches:
  - Dockerfile
  - crates/core/src/catalog.rs
  - crates/core/src/lib.rs
  - crates/core/src/spectrum.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/tests/integration.rs
  - docs/DASHBOARD.md
---

## Decided
- Prompt 1: crates/core/src/playbook.rs (Playbook/Stage/SuccessCriteria/LibraryFilter/PlaybookLibrary/FilePlaybookLibrary) loads examples/scenario-packs/playbook-library.json (12 entries, compile-time embedded via include_str! so dashboard containers ship it; $PLAYBOOK_LIBRARY overrides). Dashboard serves GET /api/playbooks + /api/playbooks/{id} with surface/level/severity/search filters.
- Prompt 2/3: Studio UI upgraded — library now API-fed and grouped by surface (static 18-entry ATTACK_LIBRARY remains as offline fallback), composer stages use API stage lists for multi-stage entries, topology select + Run composed preview executes via /api/swarm/fleet with four-way/privacy panels from the previous tranche.
- Dockerfile builder stage must COPY examples/ (include_str! of playbook-library.json broke the Docker build; local cargo passed). Scenario-pack loader skips {playbooks:[...]} files instead of erroring, so catalog --scenarios-dir on the mixed dir stays 67.

## Watch out
- SpectrumLevel serde is rename_all=UPPERCASE in core (JSON "L1"); kebab-case silently parsed zero playbooks (embedded load fell back to empty via unwrap_or_default — tests caught the count).
