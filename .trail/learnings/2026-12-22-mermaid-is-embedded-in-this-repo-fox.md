---
title: Mermaid is embedded in this repo; sibling-checkout vendoring broke diagrams
author: Fox
date: 2026-12-22
branch: feat/a2a-financial-paper-trading-validation
id: l-fe7672d0
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/dashboard/tests/integration.rs
  - docs/DASHBOARD.md
---

## Decided
- `crates/dashboard/static/vendor/mermaid.min.js` (Mermaid 13 UMD, copied from Fox-Dash's node_modules) is committed and served embedded via `include_bytes!` at `/vendor/mermaid.min.js`; `MERMAID_PATH` remains a dev override. Research (46 diagrams) and Design (11) flowcharts now render in Docker and on any host.
- Mermaid rendering is theme-aware (`mermaidOptions()` from the active fox-dash theme + CSS vars) and re-renders on theme change via stored `data-mermaid-src`; the Research header reports rendered/total diagram counts.

## Tried and ruled out
- Serving Mermaid from the sibling `../AI-Agents-Patterns/js/vendor/` path: that checkout has no `js/vendor/` on this host and Docker images have no sibling at all, so `/vendor/mermaid.min.js` 404'd and every diagram silently degraded to a code block. The sibling lookup is gone.

## Watch out
- `activateMermaid` must not re-decode entities from `dataset.mermaid`: the browser already HTML-decodes the attribute once, exactly undoing `flushCode`'s escaping; the old extra `&quot;`/`&gt;` replace chain double-decoded literal entities in diagram sources.
- Headless QA (`/tmp/opencode/cdp-mermaid.mjs`, CDP over chromium-headless-shell) iterates every Research work and Design doc and asserts rendered SVG counts — reuse it after touching mdRender/activateMermaid.
