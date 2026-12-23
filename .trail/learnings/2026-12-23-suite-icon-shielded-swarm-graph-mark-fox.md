---
title: "Suite icon: shielded swarm graph mark"
author: Fox
date: 2026-12-23
branch: feat/swarm-lab
id: l-0d949e95
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- New suite icon (crates/dashboard/static/favicon.svg, rasterized apple-touch-icon.png 512px): amber rounded tile, dark shield (control plane) enclosing a hub-and-satellite swarm graph; satellites white, bottom-right satellite red (rogue), center node amber (human driver), green dashed containment ring around the hub. Replaces the generic lightning bolt (brand mark, favicon, touch icon all use it); already-aligned colors — amber = existing accent, red/green match rogue/guarded semantics used across graphs.
- Embedded assets must live under crates/dashboard/static/ (Docker builder copies only crates/); serving via include_bytes routes like the vendored Mermaid.

## Watch out
- At 16px favicon size only the silhouette survives (amber tile + dark shield + dot cluster) — that is intended; detail is for >=32px brand/social sizes.
- Regenerate the PNG from the SVG (headless Chrome screenshot at 512px) if the SVG changes, and keep the X folder copies in sync.
