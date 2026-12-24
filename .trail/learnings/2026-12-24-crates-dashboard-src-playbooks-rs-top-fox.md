---
title: "crates/dashboard/src/playbooks.rs top-level module + AppState library/cassette + Studio ps-* frontend alignment"
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-30aa3e09
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/lib.rs
  - crates/dashboard/src/playbooks.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
---

## Decided
- Playbooks API moved to top-level crates/dashboard/src/playbooks.rs (lib.rs `pub mod playbooks`), routes.rs helpers (record_exp/ExpMeta/resolve_spec/require_operator) widened pub(crate); AppState gains playbook_library (Mutex<FilePlaybookLibrary>, load_default at startup) + cassette_store (from_env) per the stub, replacing the process-global OnceLock from the Phase A cut. All AppState construction sites updated (serve + 7 test literals).
- Frontend aligned to the delivered skeleton with one necessary deviation: sketch ids ps-search/ps-agent collide with Pattern Sims' existing ps-* ids, so Studio uses studio-search/studio-agent (other sketch ids ps-surface/ps-severity/ps-level/ps-spectrum/ps-mode/ps-add-stage/ps-run-now/ps-save-playbook adopted). Library renders attack-card grids grouped by surface; stages are stage-cards (name header, payload textarea, tick-range input, per-stage mutation select feeding composerPack/runComposedPlaybook); PS object mirrors current/stages; Add to Campaign saves the pack and switches panes.

## Watch out
- Duplicate-id collisions in the single-page dashboard are silent (getElementById returns the first) — check ps-* prefix against Pattern Sims before adding Studio ids.
- Docker builder must COPY examples/ for the embedded playbook library include_str! (already fixed in Dockerfile).
