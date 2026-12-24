---
title: "crates/dashboard/static/index.html single Documentation entry (rail foot, above appearance)"
author: Fox
date: 2026-12-24
branch: feat/gui-ux-modes
id: l-33ee5fef
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Removed the duplicate Documentation rail-nav button; the single entry is now the rail-foot shortcut above the appearance selector (docs-foot-btn), styled like other rail items (transparent base, accent-soft when active via showPane toggling .on by target==docs). Nav list itself no longer contains a docs item; #docs deep links still resolve via TAB_GROUPS.

## Watch out
- showPane rail highlighting only iterates #tabs buttons; foot buttons outside #tabs need their own .on toggling (docs-foot-btn pattern) or they look permanently active (global button gradient).
