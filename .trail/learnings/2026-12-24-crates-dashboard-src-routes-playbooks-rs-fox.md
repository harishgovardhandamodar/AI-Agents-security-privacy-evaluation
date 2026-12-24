---
title: crates/dashboard/src/routes/playbooks.rs run/promote API + Playbook Studio sub-views
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-def64e8b
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
---

## Decided
- Playbooks API moved to crates/dashboard/src/routes/playbooks.rs (submodule of routes): list/get (full objects, spectrum_level+level query aliases), POST /api/playbooks/run (library id or inline Playbook -> staged/tainted swarm run with topology/isolation/detector/enforcement overrides, ledger kind playbook_studio with spectrum/four-way/channel provenance), POST /api/playbooks/promote (regression playbook saved into the process library + VCR cassette from the source ledger record + regression_promotion child record). Library is a process-global Mutex<FilePlaybookLibrary> (embedded load_default) instead of an AppState field to avoid touching every AppState construction site.
- Frontend Studio restructured into sub-nav views (Library/Composer/Runner/Results & Regression): library is API-fed and grouped by surface (static 18-entry library kept as offline fallback), composer stages load API stage lists, Runner hosts st-run-out + Run Now via POST /api/playbooks/run, Results renders four-way grid + channel heatmap + failures with promote delegation. renderPsResults accepts counts under four_way_counts, four_way (counts object from run API), or single four_way classification (fleet).
- Dockerfile builder now COPYs examples/ (compile-time include_str! embed of playbook-library.json broke Docker builds while local cargo passed).

## Watch out
- Process-global library promotions do not persist across restarts (embedded reload); durable promotion needs a pack-dir write, deferred.
- Playbook run taint uses default share_p 0.3 over 80 ticks, so channel exposure typically saturates (all channels leak) on staged runs — silent-compromise classifications there reflect taint ubiquity, not detector failure.
