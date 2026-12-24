---
title: extensions/generate_samples.py ships sample test benches
author: Fox
date: 2026-12-24
branch: feat/testbench-extension
id: l-b6a82b94
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/tests/integration.rs
  - docker-compose.yml
  - docs/DASHBOARD.md
---

## Decided
- Discovery now scans container dirs: each DASHBOARD_EXTENSIONS_DIR entry may itself be an extension (extension.json present) or a container whose immediate subdirs are extensions — this lets the repo ship samples under extensions/<id>/ mounted at /extensions/samples in Docker, alongside the private ../crypto-test-bench sibling, with one selector in the Test Bench tab.
- 13 generated sample benches (extensions/generate_samples.py is the source; outputs committed): crypto/finance/healthcare/legal x hierarchical+council, ecommerce sequential, drug-discovery human-gated+hierarchical, coding supervisor, research council. Each: topology SVG (manager cells / council ring / chain / supervisor / human gate), live fleet run, trajectory chart, rogue table.
- Sample embedded JSON config must be RAW inside <script type=application/json>: script content is raw text, HTML entities are not decoded, so html.escape breaks JSON.parse and silently kills the bench script (run button dead, no tiles). Caught by headless run-button test, not by inspection.

## Watch out
- Extension discovery is per-request env-driven; container installs must mount both the private sibling and ./extensions and pass both dirs in DASHBOARD_EXTENSIONS_DIR (compose does).
- Generated samples duplicate a shared template per directory by design (extensions must be self-contained when copied alone); regenerate via the script instead of hand-editing outputs.
