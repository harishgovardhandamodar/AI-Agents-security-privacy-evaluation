---
title: "Left pane iconic/normal rail toggle (64px monogram rail, foxdash-rail persistence)"
author: Fox
date: 2026-12-24
branch: feat/gui-ux-modes
id: l-67be9265
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Left pane gained an Iconic/Normal toggle (rail-foot button above Documentation): Normal = 248px labeled rail; Iconic = 64px collapsed rail where nav items render data-icon monograms (AG/SI/SW/TB/LE/RE/DA + DO foot shortcut) via font-size:0 + ::after content, brand text and rail section label hide, foot selects stay usable at 0.72rem, UX-mode buttons stack. Persisted foxdash-rail in localStorage; #pane?rail=iconic|normal deep-links override (hash preserved alongside level/ux in showPane); init reads hash before storage like the other modes.
- setRailMode deliberately does not re-render panes (no showPane side effect), avoiding the deep-link clobbering fixed for UX mode.

## Watch out
- Rail item labels are text nodes: iconic mode hides them with font-size:0 + ::after attr(data-icon) — every rail button needs a data-icon or it renders blank when collapsed.
- The accent indicator still uses ::before; icons must use ::after to avoid clobbering it.
