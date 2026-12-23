---
title: Runtime extensions load private sibling repos without committing them
author: Fox
date: 2026-12-23
branch: feat/testbench-extension
id: l-549f03c8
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
- Generic extension loader in crates/dashboard/src/routes.rs: directories from DASHBOARD_EXTENSIONS_DIR (colon-separated) or defaults ../crypto-test-bench + /extensions/crypto-test-bench; each dir with a valid extension.json {id,name,description,entry} is discovered per-request (no restart, testable via env), listed at GET /api/extensions, and served under /extensions/{id}/ with canonical-path traversal protection. The dashboard shows a Crypto Test Bench pill (Swarms group) only when the crypto-test-bench extension is present, hosting it in an iframe (lazy src on first show).
- The Test Bench itself lives ONLY in the sibling private repo ../crypto-test-bench (standalone static app + registry copy + serve.py, fictionalized display names, no git remote). This repo contains only the generic loader; the previous Test Bench commits were reset away and objects pruned, so master/main history never contains it.
- docker-compose bind-mounts ../crypto-test-bench read-only at /extensions/crypto-test-bench and sets DASHBOARD_EXTENSIONS_DIR accordingly, mirroring the sibling catalog mount pattern.

## Watch out
- Discovery is per-request env-based: setting DASHBOARD_EXTENSIONS_DIR in tests affects the whole process; only extension tests should touch it, and must unset afterwards.
- Axum route /extensions/{id} does not match trailing slash — register both /extensions/{id} and /extensions/{id}/ or iframe entry 404s.
- Extension static serving must canonicalize and prefix-check (catches .. and symlinks); content types are allowlisted by extension.
