---
title: Documentation tab in dashboard left rail (above theme) with full project documentation pane
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-a0afce5e
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Added a Documentation tab to the dashboard left rail: nav button (data-tab=docs, after Research) plus a shortcut button in rail-foot directly above the theme selector, both opening the new #tab-docs pane via showPane("docs") (new docs group in TAB_GROUPS; #docs deep link works).
- Pane content is static HTML (12 sections, 6 tables): what the suite is/is-not + safety caveat, crate architecture map, spectrum L0-L5 table, four-way oracle matrix, seven privacy channels, execution modes (Synthetic/Live/Hybrid/Import), full CLI reference, dashboard tab guide incl. Playbook Studio + Test Bench extensions, Python collector library (pip/uv install + API sketch + read-only guarantee + sample integration), scenario packs/adapters, reporting/reproducibility (SARIF/OTEL/fail bundles/cassettes/ledger provenance/statistics), safety caveat. Deep dives stay in docs/architecture/.

## Watch out
- Dashboard static assets are embedded at compile time (include_bytes), so UI changes need a container rebuild to verify live; docs pane is static HTML (no fetch) so it works in the Docker image without repo docs/ access.
